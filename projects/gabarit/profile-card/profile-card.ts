import {
  booleanAttribute,
  ChangeDetectionStrategy,
  Component,
  input,
  model,
  output,
} from '@angular/core'
import { Icon } from '@masmarino/gabarit/icon'

@Component({
  selector: 'gbt-profile-card',
  template: `
    <div class="gbt-profile-card__banner">
      @if (banner(); as url) {
        <img [src]="url" alt="" />
      }
      <span class="gbt-profile-card__menu"><ng-content select="[menu]" /></span>
    </div>
    <span class="gbt-profile-card__picture"><ng-content select="[picture]" /></span>
    <div class="gbt-profile-card__body"><ng-content /></div>
  `,
  styleUrl: './profile-card.scss',
  host: {
    role: 'group',
    '[attr.aria-label]': 'label()',
    '[style.--tint]': 'tint()',
    '[style.--tint-end]': 'tintEnd() ?? tint()',
    '[class.gbt-profile-card--themed]': 'themed()',
  },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ProfileCard {
  label = input.required<string>()
  tint = input<string | null>(null)
  banner = input<string | null>(null)
  themed = input(false, { transform: booleanAttribute })
  tintEnd = input<string | null>(null)
}

@Component({
  selector: 'gbt-profile-section',
  template: `
    <h3>{{ title() }}</h3>
    <div [class.gbt-profile-section__card]="card()"><ng-content /></div>
  `,
  styleUrl: './profile-section.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ProfileSection {
  title = input.required<string>()
  card = input(false, { transform: booleanAttribute })
}

@Component({
  selector: 'gbt-profile-reply',
  imports: [Icon],
  template: `
    <input
      type="text"
      [attr.aria-label]="placeholder()"
      [attr.placeholder]="placeholder()"
      [value]="value()"
      (input)="value.set($any($event.target).value)"
      (keydown.enter)="emit()"
    />
    @if (value().trim()) {
      <button type="button" [attr.aria-label]="sendLabel()" (click)="emit()">
        <gbt-icon name="arrow-up" />
      </button>
    }
  `,
  styleUrl: './profile-reply.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ProfileReply {
  placeholder = input.required<string>()
  value = model('')
  sendLabel = input('Send')
  sent = output<string>()

  protected emit(): void {
    const words = this.value().trim()
    if (words) this.sent.emit(words)
  }
}
