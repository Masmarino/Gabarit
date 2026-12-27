import { booleanAttribute, ChangeDetectionStrategy, Component, input } from '@angular/core'

@Component({
  selector: 'gbt-code-grid',
  template: `
    @if (numbered()) {
      <ol [attr.aria-label]="label()">
        @for (item of items(); track $index) {
          <li>
            <span class="gbt-code-grid__rank" aria-hidden="true">{{ $index + 1 }}</span>
            <span class="gbt-code-grid__word">{{ item }}</span>
          </li>
        }
      </ol>
    } @else {
      <ul [attr.aria-label]="label()" class="gbt-code-grid__groups">
        @for (item of items(); track $index) {
          <li>{{ item }}</li>
        }
      </ul>
    }
  `,
  styleUrl: './code-grid.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class CodeGrid {
  items = input.required<readonly string[]>()
  label = input.required<string>()
  numbered = input(false, { transform: booleanAttribute })
}
