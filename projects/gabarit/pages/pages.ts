import {
  ChangeDetectionStrategy,
  Component,
  input,
  numberAttribute,
  TemplateRef,
} from '@angular/core'
import { NgTemplateOutlet } from '@angular/common'

@Component({
  selector: 'gbt-reading-page',
  template: `<div class="gbt-reading-page__column"><ng-content /></div>`,
  styleUrl: './reading-page.scss',
  host: {
    '[style.--width.px]': 'width()',
    '[style.--margin.px]': 'margin()',
    '[style.--top.px]': 'top()',
  },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ReadingPage {
  width = input(760, { transform: numberAttribute })
  margin = input(40, { transform: numberAttribute })
  top = input(36, { transform: numberAttribute })
}

@Component({
  selector: 'gbt-sided-page',
  template: `
    <div class="gbt-sided-page__side" role="group" tabindex="0" [attr.aria-label]="sideLabel()">
      <ng-content select="[side]" />
    </div>
    <div class="gbt-sided-page__page"><ng-content /></div>
    <ng-content select="[over]" />
  `,
  styleUrl: './sided-page.scss',
  host: { '[style.--side.px]': 'sideWidth()' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class SidedPage {
  sideLabel = input.required<string>()
  sideWidth = input(240, { transform: numberAttribute })
}

@Component({
  selector: 'gbt-settings-page',
  imports: [NgTemplateOutlet],
  template: `
    <ng-content select="[header]" />
    <div class="gbt-settings-page__under">
      <nav [attr.aria-label]="sectionsLabel()"><ng-content select="[sections]" /></nav>
      @for (open of [section()]; track open) {
        <div class="gbt-settings-page__open"><ng-container [ngTemplateOutlet]="page()" /></div>
      }
    </div>
    <ng-content />
  `,
  styleUrl: './settings-page.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class SettingsPage {
  sectionsLabel = input.required<string>()
  section = input.required<string>()
  page = input.required<TemplateRef<unknown>>()
}

@Component({
  selector: 'gbt-window-page',
  template: `
    <header>
      <h1>{{ title() }}</h1>
      <ng-content select="[action]" />
    </header>
    <main><ng-content /></main>
  `,
  styleUrl: './window-page.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class WindowPage {
  title = input.required<string>()
}
