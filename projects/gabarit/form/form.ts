import { booleanAttribute, ChangeDetectionStrategy, Component, input } from '@angular/core'
import { Icon } from '@masmarino/gabarit/icon'

@Component({
  selector: 'gbt-form',
  template: `
    @if (title()) {
      <header>
        <h1>{{ title() }}</h1>
        @if (detail()) {
          <p>{{ detail() }}</p>
        }
      </header>
    }
    <ng-content />
  `,
  styleUrl: './form.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class Form {
  title = input('')
  detail = input('')
}

@Component({
  selector: 'gbt-form-section',
  imports: [Icon],
  template: `
    @if (title()) {
      <h2>
        @if (icon(); as name) {
          <gbt-icon [name]="name" />
        }
        {{ title() }}
      </h2>
    }
    <div class="gbt-form-section__card"><ng-content /></div>
    <ng-content select="[bare]" />
    @if (note()) {
      <p>{{ note() }}</p>
    }
  `,
  styleUrl: './form-section.scss',
  host: { '[class.gbt-form-section--separated]': 'separated()' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class FormSection {
  title = input('')
  icon = input<string | null>(null)
  note = input('')
  separated = input(false, { transform: booleanAttribute })
}

@Component({
  selector: 'gbt-form-row',
  template: `<ng-content />`,
  styleUrl: './form-row.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class FormRow {}

@Component({
  selector: 'button[gbtFormRowButton]',
  imports: [Icon],
  template: `
    @if (icon(); as name) {
      <gbt-icon [name]="name" />
    }
    <span><ng-content /></span>
  `,
  styleUrl: './form-row-button.scss',
  host: { '[class.gbt-form-row-button--destructive]': 'destructive()' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class FormRowButton {
  icon = input<string | null>(null)
  destructive = input(false, { transform: booleanAttribute })
}

@Component({
  selector: 'gbt-labeled-content',
  template: `
    <span class="gbt-labeled-content__title">{{ title() }}</span>
    <span class="gbt-labeled-content__value"><ng-content /></span>
  `,
  styleUrl: './labeled-content.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class LabeledContent {
  title = input.required<string>()
}
