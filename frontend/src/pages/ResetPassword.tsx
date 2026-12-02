import { useState, type FormEvent } from 'react'
import { Link, useSearchParams } from 'react-router-dom'
import { resetPassword } from '@/api'
import { Button } from '@/components/ui/button'
import { Input } from '@/components/ui/input'

export function ResetPassword() {
  const [searchParams] = useSearchParams()
  const token = searchParams.get('token')?.trim() ?? ''
  const [password, setPassword] = useState('')
  const [confirmPassword, setConfirmPassword] = useState('')
  const [submitting, setSubmitting] = useState(false)
  const [error, setError] = useState<string | null>(null)
  const [done, setDone] = useState(false)

  async function handleSubmit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault()

    if (password.length < 8) {
      setError('Password must be at least 8 characters.')
      return
    }

    if (password !== confirmPassword) {
      setError('Passwords do not match.')
      return
    }

    setSubmitting(true)
    setError(null)
    try {
      await resetPassword({ token, new_password: password })
      setPassword('')
      setConfirmPassword('')
      setDone(true)
    } catch (e: unknown) {
      setError(e instanceof Error ? e.message : String(e))
    } finally {
      setSubmitting(false)
    }
  }

  return (
    <div>
      <section
        aria-labelledby="reset-heading"
        className="relative overflow-hidden bg-white"
      >
        <div
          aria-hidden="true"
          className="grid-live pointer-events-none absolute inset-0 opacity-[0.06]"
        />
        <div className="relative mx-auto w-full max-w-[1280px] px-6 md:px-12">
          <p className="type-label border-b border-line py-6 text-ink-muted">
            06 / RESET PASSWORD
          </p>

          <div className="py-12 md:py-16">
            <div className="reveal max-w-[54ch]">
              <h1 id="reset-heading" className="type-h1 text-ink">
                Set a new{' '}
                <em className="font-normal italic text-mulberry">password</em>.
              </h1>
              <p className="type-lede mt-6 text-ink-muted">
                Choose a password of at least 8 characters, then sign in with
                it.
              </p>
            </div>
          </div>
        </div>
      </section>

      <div className="mx-auto w-full max-w-[1280px] px-6 py-10 md:px-12 md:py-16">
        <div className="max-w-[560px]">
          {!token ? (
            <section
              aria-labelledby="reset-missing-heading"
              className="corner-ticks relative rounded-slab border border-line-strong bg-white p-6 md:p-8"
            >
              <span className="tick" aria-hidden="true" />
              <span className="tick" aria-hidden="true" />
              <span className="tick" aria-hidden="true" />
              <span className="tick" aria-hidden="true" />

              <div className="inline-flex items-center gap-2">
                <span className="status-dot text-ink" aria-hidden="true" />
                <span className="type-label text-ink">LINK / INCOMPLETE</span>
              </div>

              <h2
                id="reset-missing-heading"
                className="type-h2 mt-4 text-ink"
              >
                This reset link carries no token.
              </h2>
              <p className="type-ui mt-2 text-ink-muted">
                Open the link from your reset e-mail, or request a new one from
                the sign-in page.
              </p>

              <div className="mt-8">
                <Button asChild>
                  <Link to="/login">Back to sign in</Link>
                </Button>
              </div>
            </section>
          ) : done ? (
            <section
              aria-labelledby="reset-done-heading"
              className="corner-ticks relative rounded-slab border border-line-strong bg-white p-6 md:p-8"
            >
              <span className="tick" aria-hidden="true" />
              <span className="tick" aria-hidden="true" />
              <span className="tick" aria-hidden="true" />
              <span className="tick" aria-hidden="true" />

              <div className="inline-flex items-center gap-2">
                <span className="live-dot" aria-hidden="true" />
                <span className="type-label text-ink">PASSWORD / UPDATED</span>
              </div>

              <h2 id="reset-done-heading" className="type-h2 mt-4 text-ink">
                Password updated.
              </h2>
              <p role="status" className="type-ui mt-2 text-ink-muted">
                Your new password is active. Sign in to open a session.
              </p>

              <div className="mt-8">
                <Button asChild>
                  <Link to="/login">Sign in</Link>
                </Button>
              </div>
            </section>
          ) : (
            <section
              aria-labelledby="reset-form-heading"
              className="corner-ticks relative rounded-slab border border-line bg-white p-6 md:p-8"
            >
              <span className="tick" aria-hidden="true" />
              <span className="tick" aria-hidden="true" />
              <span className="tick" aria-hidden="true" />
              <span className="tick" aria-hidden="true" />

              <p className="type-label text-ink-muted">01 / NEW CREDENTIAL</p>
              <h2 id="reset-form-heading" className="type-h2 mt-4 text-ink">
                Choose a new password
              </h2>
              <p className="type-ui mt-2 text-ink-muted">
                Enter it twice to confirm; the link stays valid for one use.
              </p>

              <form className="mt-8 space-y-6" onSubmit={handleSubmit}>
                <div className="space-y-2">
                  <div className="flex items-baseline justify-between gap-3">
                    <label
                      htmlFor="reset-password"
                      className="type-label text-ink-muted"
                    >
                      New password
                    </label>
                    <span className="type-ui text-ink-muted">Required</span>
                  </div>
                  <Input
                    id="reset-password"
                    name="new_password"
                    type="password"
                    autoComplete="new-password"
                    minLength={8}
                    maxLength={128}
                    required
                    placeholder="Minimum 8 characters"
                    value={password}
                    onChange={(e) => setPassword(e.target.value)}
                  />
                </div>

                <div className="space-y-2">
                  <div className="flex items-baseline justify-between gap-3">
                    <label
                      htmlFor="reset-confirm-password"
                      className="type-label text-ink-muted"
                    >
                      Confirm password
                    </label>
                    <span className="type-ui text-ink-muted">Required</span>
                  </div>
                  <Input
                    id="reset-confirm-password"
                    name="confirm_password"
                    type="password"
                    autoComplete="new-password"
                    minLength={8}
                    maxLength={128}
                    required
                    placeholder="Repeat the password"
                    value={confirmPassword}
                    onChange={(e) => setConfirmPassword(e.target.value)}
                  />
                </div>

                {error ? (
                  <div
                    role="alert"
                    className="flex flex-wrap items-baseline gap-x-3 gap-y-1 border border-destructive/40 bg-white px-4 py-3"
                  >
                    <span className="type-label text-destructive">Error</span>
                    <span className="type-ui text-destructive">{error}</span>
                  </div>
                ) : null}

                <div className="flex flex-wrap items-center gap-6 pt-2">
                  <Button type="submit" disabled={submitting}>
                    {submitting ? 'Updating…' : 'Update password'}
                  </Button>
                  <Link
                    to="/login"
                    className="type-ui text-mulberry underline underline-offset-4 hover:decoration-rose"
                  >
                    Back to sign in
                  </Link>
                </div>
              </form>
            </section>
          )}
        </div>
      </div>
    </div>
  )
}
