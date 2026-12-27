import { ChangeDetectionStrategy, Component, input } from '@angular/core'

@Component({
  selector: 'gbt-quote, button[gbtQuote]',
  template: `
    <span class="gbt-quote__author">{{ author() }}</span>
    <span class="gbt-quote__text"><ng-content /></span>
  `,
  styleUrl: './quote.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class Quote {
  author = input.required<string>()
}
