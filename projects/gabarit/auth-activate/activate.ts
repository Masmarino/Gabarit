import { ChangeDetectionStrategy, Component, computed, input, output, signal } from '@angular/core'
import { FormsModule } from '@angular/forms'
import type { Observable } from 'rxjs'
import { Alert } from '@masmarino/gabarit/alert'
import {
  type ActivateFailure,
  type ActivateLabels,
  AuthFooter,
  AuthPanel,
  DEFAULT_ACTIVATE_LABELS,
  TokenPasswordForm,
  USERNAME_PATTERN,
  authLabels,
  problemMessage,
  usernameProblem,
} from '@masmarino/gabarit/auth'
import { Button } from '@masmarino/gabarit/button'
import { EmptyState } from '@masmarino/gabarit/empty-state'
import { GbtInput } from '@masmarino/gabarit/input'

let nextId = 0

@Component({
  selector: 'gbt-auth-activate',
  imports: [FormsModule, Button, GbtInput, Alert, AuthFooter, AuthPanel, EmptyState],
  templateUrl: './activate.html',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class AuthActivate extends TokenPasswordForm {
  labels = input<Partial<ActivateLabels>>({})
  chooseUsername = input(false)
  usernamePattern = input<RegExp>(USERNAME_PATTERN)
  activated = output<void>()

  protected readonly text = authLabels('activate', DEFAULT_ACTIVATE_LABELS, this.labels)
  protected readonly id = `gbt-activate-${nextId++}`
  protected username = signal('')

  protected intro = computed(() =>
    this.chooseUsername() ? this.text().introWithUsername : this.text().intro,
  )
  protected usernameFieldError = computed(() =>
    this.chooseUsername() && this.attempted()
      ? problemMessage(usernameProblem(this.username(), this.usernamePattern()), {
          empty: this.text().usernameEmpty,
          invalid: this.text().usernameInvalid,
        })
      : null,
  )

  protected override send(token: string): Observable<void> {
    return this.chooseUsername()
      ? this.auth.activate(token, this.password(), this.username().trim())
      : this.auth.activate(token, this.password())
  }

  protected override succeeded(): void {
    this.activated.emit()
  }

  protected override firstField(): string {
    return this.chooseUsername() ? 'username' : super.firstField()
  }

  protected override firstWrongField(): string | null {
    return this.chooseUsername() && usernameProblem(this.username(), this.usernamePattern())
      ? 'username'
      : super.firstWrongField()
  }

  protected override failureMessage(failure: ActivateFailure): string {
    const text = this.text()
    if (this.chooseUsername()) {
      switch (failure) {
        case 'username-reserved':
          return text.usernameReserved
        case 'username-taken':
          return text.usernameTaken
        case 'username-invalid':
          return text.usernameInvalid
      }
    }
    return super.failureMessage(failure)
  }
}
