import {
  booleanAttribute,
  ChangeDetectionStrategy,
  Component,
  computed,
  input,
  output,
} from '@angular/core'

export interface Reaction {
  emoji: string
  mine?: boolean
}

@Component({
  selector: 'button[gbtReactions]',
  template: `
    @for (reaction of ordered(); track reaction.emoji) {
      <span class="gbt-reactions__bubble" [class.gbt-reactions__bubble--mine]="reaction.mine">{{
        reaction.emoji
      }}</span>
    }
  `,
  styleUrl: './reactions.scss',
  host: { '[class.gbt-reactions--mine]': 'mine()' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ReactionCluster {
  reactions = input.required<readonly Reaction[]>()
  mine = input(false, { transform: booleanAttribute })

  protected readonly ordered = computed(() => [...this.reactions()])
}

@Component({
  selector: 'gbt-reaction-bar',
  template: `
    @for (emoji of emojis(); track emoji.emoji) {
      <button
        type="button"
        [attr.aria-label]="emoji.label"
        [attr.aria-pressed]="emoji.emoji === chosen()"
        (click)="choose.emit(emoji.emoji)"
      >
        {{ emoji.emoji }}
      </button>
    }
    <ng-content />
  `,
  styleUrl: './reaction-bar.scss',
  host: { role: 'group', '[attr.aria-label]': 'label()' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ReactionBar {
  emojis = input.required<readonly { emoji: string; label: string }[]>()
  chosen = input<string | null>(null)
  label = input('Reactions')
  choose = output<string>()
}

@Component({
  selector: 'gbt-reaction-row',
  template: `
    <ng-content select="[avatar]" />
    <span class="gbt-reaction-row__words">
      <span class="gbt-reaction-row__name">{{ name() }}</span>
      @if (detail()) {
        <span class="gbt-reaction-row__detail">{{ detail() }}</span>
      }
    </span>
    <span class="gbt-reaction-row__emoji">{{ emoji() }}</span>
    <ng-content />
  `,
  styleUrl: './reaction-row.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ReactionRow {
  name = input.required<string>()
  emoji = input.required<string>()
  detail = input('')
}
