import { ChangeDetectionStrategy, Component, input, numberAttribute } from '@angular/core'

@Component({
  selector: 'gbt-media-shelf',
  template: `<div class="gbt-media-shelf__covers"><ng-content /></div>`,
  styleUrl: './media-shelf.scss',
  host: {
    role: 'group',
    tabindex: '0',
    '[attr.aria-label]': 'label()',
    '[style.--margin.px]': 'margin()',
  },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class MediaShelf {
  label = input.required<string>()
  /** How far it reaches out of its column on each side. */
  margin = input(0, { transform: numberAttribute })
}

@Component({
  selector: 'button[gbtMediaCard]',
  template: `
    <ng-content />
    <span class="gbt-media-card__title">{{ title() }}</span>
    <span class="gbt-media-card__subtitle">{{ subtitle() }}</span>
  `,
  styleUrl: './media-card.scss',
  host: { '[style.width.px]': 'width()' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class MediaCard {
  title = input.required<string>()
  subtitle = input('')

  width = input(140, { transform: numberAttribute })
}

@Component({
  selector: 'gbt-media-header',
  template: `
    <span class="gbt-media-header__cover"><ng-content select="[cover]" /></span>
    <div class="gbt-media-header__words">
      <span class="gbt-media-header__kind">{{ kind() }}</span>
      <h1>{{ title() }}</h1>
      @if (subtitle()) {
        <span class="gbt-media-header__subtitle">{{ subtitle() }}</span>
      }
      <div class="gbt-media-header__actions"><ng-content /></div>
    </div>
  `,
  styleUrl: './media-header.scss',
  host: { '[style.--glow]': 'glow()' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class MediaHeader {
  kind = input.required<string>()
  title = input.required<string>()
  subtitle = input('')

  glow = input<string | null>(null)
}
