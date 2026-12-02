use mongodb::bson::{DateTime, Document, doc};
use mongodb::{Collection, Database};
use rand::RngCore;
use sha2::{Digest, Sha256};

use crate::models::ModelError;

const TOKEN_BYTES: usize = 32;
const RESET_TTL_MILLIS: i64 = 60 * 60 * 1000;

fn hash_token(raw_token: &str) -> String {
    let digest = Sha256::digest(raw_token.as_bytes());
    hex::encode(digest)
}

/// Single-use password reset tokens. Only the SHA-256 hash of a token is
/// stored; the raw token travels once through the reset mail.
#[derive(Debug, Clone)]
pub struct PasswordResetStore {
    resets: Collection<Document>,
}

impl PasswordResetStore {
    pub fn new(db: &Database) -> Self {
        Self {
            resets: db.collection("password_resets"),
        }
    }

    /// Replaces every existing token of `user_id` with a fresh 1-hour token and
    /// returns the raw token.
    pub async fn create(&self, user_id: u64) -> Result<String, ModelError> {
        self.delete_for_user(user_id).await?;
        let mut bytes = [0_u8; TOKEN_BYTES];
        rand::rng().fill_bytes(&mut bytes);
        let raw_token = hex::encode(bytes);

        let now = DateTime::now();
        let uid = i64::try_from(user_id).map_err(ModelError::internal)?;
        self.resets
            .insert_one(doc! {
                "_id": hash_token(&raw_token),
                "user_id": uid,
                "expires_at": DateTime::from_millis(now.timestamp_millis() + RESET_TTL_MILLIS),
            })
            .await
            .map_err(ModelError::internal)?;
        Ok(raw_token)
    }

    /// Claims an unexpired token and returns its `user_id`. The token is
    /// deleted on the way out, so a second use finds nothing.
    pub async fn consume(&self, raw_token: &str) -> Result<u64, ModelError> {
        let token = raw_token.trim();
        if token.is_empty() {
            return Err(ModelError::Invalid(
                "invalid or expired password reset token",
            ));
        }
        let claimed = self
            .resets
            .find_one_and_delete(doc! {
                "_id": hash_token(token),
                "expires_at": { "$gt": DateTime::now() },
            })
            .await
            .map_err(ModelError::internal)?
            .ok_or(ModelError::Invalid(
                "invalid or expired password reset token",
            ))?;
        let raw_id = claimed
            .get_i64("user_id")
            .map_err(|_| ModelError::Internal("corrupt password reset document".to_owned()))?;
        u64::try_from(raw_id)
            .map_err(|_| ModelError::Internal("corrupt password reset document".to_owned()))
    }

    /// Deletes every reset token belonging to `user_id`.
    pub async fn delete_for_user(&self, user_id: u64) -> Result<(), ModelError> {
        let uid = i64::try_from(user_id).map_err(ModelError::internal)?;
        self.resets
            .delete_many(doc! { "user_id": uid })
            .await
            .map_err(ModelError::internal)?;
        Ok(())
    }
}
