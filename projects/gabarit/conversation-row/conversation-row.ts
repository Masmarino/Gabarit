import {
  booleanAttribute,
  ChangeDetectionStrategy,
  Component,
  input,
  numberAttribute,
} from '@angular/core'
import { Icon } from '@masmarino/gabarit/icon'
import { MentionCount } from '@masmarino/gabarit/mention-count'

@Component({
  selector: 'button[gbtConversationRow], a[gbtConversationRow]',
  imports: [Icon, MentionCount],
  template: `
    <ng-content />
    <span class="gbt-conversation-row__words">
      <span class="gbt-conversation-row__line">
        <span class="gbt-conversation-row__title">{{ title() }}</span>
        @if (muted()) {
          <gbt-icon name="bell-off" class="gbt-conversation-row__muted" />
          <span class="gbt-conversation-row__told">{{ mutedLabel() }}</span>
        }
        <span
          class="gbt-conversation-row__time"
          [class.gbt-conversation-row__time--new]="unread() > 0"
          >{{ time() }}</span
        >
      </span>
      <span class="gbt-conversation-row__line">
        <span
          class="gbt-conversation-row__preview"
          [class.gbt-conversation-row__preview--typing]="typing()"
          >{{ typing() || preview() }}</span
        >
        @if (unread() > 0) {
          <gbt-mention-count [count]="unread()" />
          <span class="gbt-conversation-row__told">{{ unread() }} {{ unreadLabel() }}</span>
        }
      </span>
    </span>
  `,
  styleUrl: './conversation-row.scss',
  host: {
    '[attr.aria-current]': "selected() ? 'true' : null",
    '[class.gbt-conversation-row--selected]': 'selected()',
  },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ConversationRow {
  title = input.required<string>()
  time = input('')
  preview = input('')
  typing = input('')
  unread = input(0, { transform: numberAttribute })
  unreadLabel = input('unread')
  muted = input(false, { transform: booleanAttribute })
  mutedLabel = input('muted')
  selected = input(false, { transform: booleanAttribute })
}

@Component({
  selector: 'button[gbtConversationTile], a[gbtConversationTile]',
  template: `
    <span class="gbt-conversation-tile__photo">
      <ng-content />
      @if (unread()) {
        <span class="gbt-conversation-tile__dot"></span>
      }
    </span>
    <span class="gbt-conversation-tile__title">{{ title() }}</span>
    @if (unread()) {
      <span class="gbt-conversation-row__told">{{ unreadLabel() }}</span>
    }
  `,
  styleUrl: './conversation-tile.scss',
  host: {
    '[attr.aria-current]': "selected() ? 'true' : null",
    '[class.gbt-conversation-tile--selected]': 'selected()',
  },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ConversationTile {
  title = input.required<string>()
  unread = input(false, { transform: booleanAttribute })
  unreadLabel = input('unread')
  selected = input(false, { transform: booleanAttribute })
}
