import {
  booleanAttribute,
  ChangeDetectionStrategy,
  Component,
  input,
  numberAttribute,
} from '@angular/core'
import { Icon } from '@masmarino/gabarit/icon'

@Component({
  selector: 'button[gbtMailRow]',
  imports: [Icon],
  template: `
    <span class="gbt-mail-row__portrait">
      <ng-content select="[portrait]" />
      @if (unread()) {
        <span class="gbt-mail-row__dot"></span>
      }
    </span>
    <span class="gbt-mail-row__words">
      <span class="gbt-mail-row__head">
        @if (starred()) {
          <gbt-icon class="gbt-mail-row__star" name="star" />
        }
        <span class="gbt-mail-row__from">{{ from() }}</span>
        @if (count() > 1) {
          <span class="gbt-mail-row__count">{{ count() }}</span>
        }
        <ng-content select="[mark]" />
        <span class="gbt-mail-row__time">{{ time() }}</span>
      </span>
      <span class="gbt-mail-row__subject">{{ subject() }}</span>
      <span class="gbt-mail-row__excerpt">{{ excerpt() }}</span>
      @if (folder()) {
        <span class="gbt-mail-row__folder"><gbt-icon name="folder" /> {{ folder() }}</span>
      }
    </span>
    @if (unread()) {
      <span class="gbt-mail-row__told">{{ unreadLabel() }}</span>
    }
  `,
  styleUrl: './mail-row.scss',
  host: {
    '[class.gbt-mail-row--unread]': 'unread()',
    '[attr.aria-current]': "chosen() ? 'true' : null",
  },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class MailRow {
  from = input.required<string>()
  subject = input.required<string>()
  excerpt = input('')
  time = input('')
  unread = input(false, { transform: booleanAttribute })
  unreadLabel = input('unread')
  starred = input(false, { transform: booleanAttribute })
  count = input(1, { transform: numberAttribute })
  folder = input('')
  chosen = input(false, { transform: booleanAttribute })
}

@Component({
  selector: 'button[gbtFoldedMail]',
  template: `
    <ng-content />
    <span class="gbt-folded-mail__from">{{ from() }}</span>
    <span class="gbt-folded-mail__excerpt">{{ excerpt() }}</span>
    <span class="gbt-folded-mail__time">{{ time() }}</span>
  `,
  styleUrl: './folded-mail.scss',
  host: { 'aria-expanded': 'false' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class FoldedMail {
  from = input.required<string>()
  excerpt = input('')
  time = input('')
}

@Component({
  selector: 'gbt-mail-paper',
  template: `<ng-content />`,
  styleUrl: './mail-paper.scss',
  host: { '[style.background]': 'ground()', '[class.gbt-mail-paper--own]': '!!ground()' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class MailPaper {
  ground = input<string | null>(null)
}

@Component({
  selector: 'gbt-picture-place',
  template: `<ng-content />`,
  styleUrl: './picture-place.scss',
  host: { '[style.width.px]': 'width()', '[style.height.px]': 'height()' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class PicturePlace {
  width = input(200, { transform: numberAttribute })
  height = input(120, { transform: numberAttribute })
}

@Component({
  selector: 'gbt-address-token',
  template: `
    <ng-content select="[portrait]" />
    <span class="gbt-address-token__name">{{ name() }}</span>
    @if (address()) {
      <span class="gbt-address-token__address">{{ address() }}</span>
    }
    @if (!valid()) {
      <span class="gbt-address-token__told">{{ invalidLabel() }}</span>
    }
    <ng-content />
  `,
  styleUrl: './address-token.scss',
  host: { '[class.gbt-address-token--wrong]': '!valid()' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class AddressToken {
  name = input.required<string>()
  address = input('')
  valid = input(true, { transform: booleanAttribute })
  invalidLabel = input('not an address')
}

@Component({
  selector: 'gbt-header-line',
  template: `
    <span class="gbt-header-line__title">{{ title() }}</span>
    <ng-content />
  `,
  styleUrl: './header-line.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class HeaderLine {
  title = input.required<string>()
}
