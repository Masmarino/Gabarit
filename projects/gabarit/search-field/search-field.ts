import {
  ChangeDetectionStrategy,
  Component,
  ElementRef,
  input,
  model,
  viewChild,
} from '@angular/core'
import { Icon } from '@masmarino/gabarit/icon'

@Component({
  selector: 'gbt-search-field',
  imports: [Icon],
  template: `
    @if (icon(); as name) {
      <gbt-icon [name]="name" />
    }
    <input
      #field
      type="search"
      [value]="value()"
      [placeholder]="placeholder()"
      [attr.aria-label]="label()"
      (input)="value.set(field.value)"
    />
    @if (value()) {
      <button type="button" [attr.aria-label]="clearLabel()" (click)="clear()">
        <gbt-icon name="circle-x" />
      </button>
    }
    <ng-content />
  `,
  styleUrl: './search-field.scss',
  host: { '[attr.data-size]': 'size()' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class SearchField {
  label = input.required<string>()
  placeholder = input('')
  value = model('')
  icon = input<string | null>('search')
  size = input<'small' | 'medium' | 'large'>('medium')
  clearLabel = input('Clear')

  private readonly field = viewChild.required<ElementRef<HTMLInputElement>>('field')

  clear() {
    this.value.set('')
    this.field().nativeElement.focus()
  }
}
