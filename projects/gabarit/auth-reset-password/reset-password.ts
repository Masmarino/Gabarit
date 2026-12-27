import { ChangeDetectionStrategy, Component, input, output } from '@angular/core'
import { FormsModule } from '@angular/forms'
import type { Observable } from 'rxjs'
import { Alert } from '@masmarino/gabarit/alert'
import {
  AuthFooter,
  AuthPanel,
  DEFAULT_RESET_PASSWORD_LABELS,
  type ResetPasswordLabels,
  TokenPasswordForm,
  authLabels,
} from '@masmarino/gabarit/auth'
import { Button } from '@masmarino/gabarit/button'
import { EmptyState } from '@masmarino/gabarit/empty-state'
import { GbtInput } from '@masmarino/gabarit/input'

let nextId = 0

@Component({
  selector: 'gbt-auth-reset-password',
  imports: [FormsModule, Button, GbtInput, Alert, AuthFooter, AuthPanel, EmptyState],
  templateUrl: './reset-password.html',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class AuthResetPassword extends TokenPasswordForm {
  labels = input<Partial<ResetPasswordLabels>>({})
  passwordReset = output<void>()

  protected readonly text = authLabels('resetPassword', DEFAULT_RESET_PASSWORD_LABELS, this.labels)
  protected readonly id = `gbt-reset-password-${nextId++}`

  protected override send(token: string): Observable<void> {
    return this.auth.resetPassword(token, this.password())
  }

  protected override succeeded(): void {
    this.passwordReset.emit()
  }
}
