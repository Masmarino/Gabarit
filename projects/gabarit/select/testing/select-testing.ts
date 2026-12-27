import { Component } from '@angular/core'
import { FormControl, FormGroup, ReactiveFormsModule } from '@angular/forms'
import { Select, SelectOption } from '../select'

export const ROLE_OPTIONS: SelectOption[] = [
  { value: 'read', label: 'read', icon: 'eye' },
  { value: 'write', label: 'write' },
]

@Component({
  imports: [ReactiveFormsModule, Select],
  template: `
    <form [formGroup]="form">
      <gbt-select label="Rôle" [options]="options" formControlName="role" />
    </form>
  `,
})
export class SingleSelectHost {
  options = ROLE_OPTIONS
  form = new FormGroup({ role: new FormControl<string | null>(null) })
}

@Component({
  imports: [ReactiveFormsModule, Select],
  template: `
    <form [formGroup]="form">
      <gbt-select
        label="Sévérités"
        [options]="options"
        [multiple]="true"
        formControlName="severities"
      />
    </form>
  `,
})
export class MultiSelectHost {
  options = ROLE_OPTIONS
  form = new FormGroup({ severities: new FormControl<string[]>([]) })
}

@Component({
  imports: [Select],

  template: `
    <!-- Stands in for gbt-modal's document-level Escape listener — not a
    real interactive control, so the a11y lint rules about focusability
    don't apply here. -->
    <!-- eslint-disable-next-line @angular-eslint/template/interactive-supports-focus -->
    <div (keydown.escape)="ancestorEscapeCount = ancestorEscapeCount + 1">
      <gbt-select label="Rôle" [options]="options" />
    </div>
  `,
})
export class SelectInsideEscapeListenerHost {
  options = ROLE_OPTIONS
  ancestorEscapeCount = 0
}
