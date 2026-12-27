import { booleanAttribute, ChangeDetectionStrategy, Component, input, output } from '@angular/core'
import { Icon } from '@masmarino/gabarit/icon'
import { TextLink } from '@masmarino/gabarit/text-link'

@Component({
  selector: 'button[gbtIdea]',
  imports: [Icon],
  template: `
    <gbt-icon [name]="icon()" />
    <span class="gbt-idea__text"><ng-content /></span>
    @if (look() === 'row') {
      <gbt-icon name="chevron-right" class="gbt-idea__end" />
    }
  `,
  styleUrl: './idea.scss',
  host: { '[attr.data-look]': 'look()' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class Idea {
  look = input<'card' | 'row' | 'pill'>('card')
  icon = input('sparkles')
}

@Component({
  selector: 'gbt-suggestion',
  imports: [Icon, TextLink],
  template: `
    <button type="button" class="gbt-suggestion__main" [disabled]="done()" (click)="accept.emit()">
      <gbt-icon [name]="done() ? 'circle-check' : icon()" [class.gbt-suggestion__done]="done()" />
      <span class="gbt-suggestion__words">
        <span class="gbt-suggestion__title">{{ title() }}</span>
        <span class="gbt-suggestion__detail">{{ detail() }}</span>
        @if (warning() && !done()) {
          <span class="gbt-suggestion__warning"
            ><gbt-icon name="alert-triangle" />{{ warning() }}</span
          >
        }
      </span>
    </button>
    @if (done() && undoLabel()) {
      <button gbtTextLink type="button" [strong]="true" (click)="undo.emit()">
        {{ undoLabel() }}
      </button>
    } @else if (!done() && dismissLabel()) {
      <button
        type="button"
        class="gbt-suggestion__close"
        [attr.aria-label]="dismissLabel()"
        (click)="dismiss.emit()"
      >
        <gbt-icon name="x" />
      </button>
    }
  `,
  styleUrl: './suggestion.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class Suggestion {
  title = input.required<string>()
  detail = input('')
  icon = input('sparkles')
  warning = input('')
  done = input(false, { transform: booleanAttribute })
  dismissLabel = input('Dismiss')
  undoLabel = input('')
  accept = output<void>()
  dismiss = output<void>()
  undo = output<void>()
}

@Component({
  selector: 'gbt-suggestion-card',
  imports: [Icon],
  template: `
    <div class="gbt-suggestion-card__head">
      <gbt-icon [name]="icon()" />
      <span class="gbt-suggestion-card__title">{{ title() }}</span>
      <ng-content select="[actions]" />
    </div>
    <ng-content />
  `,
  styleUrl: './suggestion-card.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class SuggestionCard {
  title = input.required<string>()
  icon = input('sparkles')
}

@Component({
  selector: 'button[gbtSuggestionItem]',
  imports: [Icon],
  template: `
    @if (icon(); as name) {
      <gbt-icon [name]="name" />
    }
    <span class="gbt-suggestion-item__words">
      <span>{{ title() }}</span>
      @if (detail()) {
        <span class="gbt-suggestion-item__detail">{{ detail() }}</span>
      }
    </span>
    <gbt-icon [name]="accepted() ? 'check' : 'arrow-right'" />
  `,
  styleUrl: './suggestion-item.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class SuggestionItem {
  title = input.required<string>()
  detail = input('')
  icon = input<string | null>(null)
  accepted = input(false, { transform: booleanAttribute })
}

@Component({
  selector: 'gbt-approval-card',
  template: `
    <span class="gbt-approval-card__question">{{ question() }}</span>
    <div class="gbt-approval-card__answers"><ng-content /></div>
  `,
  styleUrl: './approval-card.scss',
  host: { role: 'group', '[attr.aria-label]': 'question()' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ApprovalCard {
  question = input.required<string>()
}
