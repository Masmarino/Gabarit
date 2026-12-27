import { booleanAttribute, ChangeDetectionStrategy, Component, input } from '@angular/core'

@Component({
  selector: 'button[gbtSearchResult]',
  template: `
    <span class="gbt-search-result__portrait"><ng-content select="[portrait]" /></span>
    <span class="gbt-search-result__words">
      <span class="gbt-search-result__head">
        <span class="gbt-search-result__title">{{ title() }}</span>
        <span class="gbt-search-result__place">{{ place() }}</span>
        <span class="gbt-search-result__time">{{ time() }}</span>
      </span>
      <span class="gbt-search-result__excerpt">
        @for (piece of excerpt(); track $index) {
          @if (piece.found) {
            <mark>{{ piece.text }}</mark>
          } @else {
            {{ piece.text }}
          }
        }
      </span>
    </span>
  `,
  styleUrl: './search-result.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class SearchResult {
  title = input.required<string>()
  place = input('')
  time = input('')
  excerpt = input<readonly { text: string; found?: boolean }[]>([])
}

@Component({
  selector: 'button[gbtSuggestionRow]',
  template: `
    <span class="gbt-suggestion-row__leading"><ng-content /></span>
    <span class="gbt-suggestion-row__words">
      <span class="gbt-suggestion-row__title">{{ title() }}</span>
      <span class="gbt-suggestion-row__detail">
        @if (typed()) {
          <strong>{{ typed() }}</strong>
        }
        {{ detail() }}
      </span>
    </span>
  `,
  styleUrl: './suggestion-row.scss',
  host: {
    '[class.gbt-suggestion-row--stacked]': 'stacked()',
    '[class.gbt-suggestion-row--highlighted]': 'highlighted()',
  },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class SuggestionRow {
  title = input.required<string>()
  detail = input('')
  typed = input('')
  stacked = input(false, { transform: booleanAttribute })
  highlighted = input(false, { transform: booleanAttribute })
}
