import { signal } from '@angular/core'
import { classifyPasswordFailure } from './mfa-errors'

export interface PasswordPromptMessages {
  wrongPassword: string
  tooManyAttempts: string
  failed: string
}

/** The password asked before a sensitive action: its value, its field error and its notice. */
export class PasswordPrompt {
  readonly password = signal('')
  readonly error = signal<string | null>(null)
  readonly notice = signal('')

  setPassword(value: string): void {
    this.password.set(value)
    this.clearMessages()
  }

  clearMessages(): void {
    this.error.set(null)
    this.notice.set('')
  }

  reset(): void {
    this.setPassword('')
  }

  failed(err: unknown, messages: PasswordPromptMessages): void {
    switch (classifyPasswordFailure(err)) {
      case 'wrong-password':
        this.error.set(messages.wrongPassword)
        break
      case 'rate-limited':
        this.notice.set(messages.tooManyAttempts)
        break
      default:
        this.notice.set(messages.failed)
    }
  }
}
