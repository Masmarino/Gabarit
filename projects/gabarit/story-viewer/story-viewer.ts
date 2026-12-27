import {
  ChangeDetectionStrategy,
  Component,
  computed,
  input,
  numberAttribute,
  output,
} from '@angular/core'
import { Icon } from '@masmarino/gabarit/icon'
import { Avatar } from '@masmarino/gabarit/avatar'

@Component({
  selector: 'gbt-story-card',
  template: `
    @if (picture(); as url) {
      <img [src]="url" [alt]="pictureLabel()" />
    }
    @if (words()) {
      <p class="gbt-story-card__words">
        <span>{{ words() }}</span>
      </p>
    }
    @if (at() > 0) {
      <button
        type="button"
        class="gbt-story-card__back"
        [attr.aria-label]="backLabel()"
        (click)="back.emit()"
      ></button>
    }
    <button
      type="button"
      class="gbt-story-card__next"
      [attr.aria-label]="nextLabel()"
      (click)="next.emit()"
    ></button>
    <div class="gbt-story-card__top">
      <div class="gbt-story-card__lines" aria-hidden="true">
        @for (line of lines(); track $index) {
          <span [class.gbt-story-card__seen]="line"></span>
        }
      </div>
      <ng-content select="[head]" />
    </div>
    <div class="gbt-story-card__foot"><ng-content /></div>
  `,
  styleUrl: './story-card.scss',
  host: {
    role: 'group',
    '[attr.aria-label]': 'label()',
    '[style.--color]': 'color()',
    '[class.gbt-story-card--pictured]': '!!picture()',
  },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class StoryCard {
  label = input.required<string>()
  color = input('#5a4a6e')
  picture = input<string | null>(null)
  pictureLabel = input('')
  words = input('')
  count = input(1, { transform: numberAttribute })
  at = input(0, { transform: numberAttribute })
  backLabel = input('Previous story')
  nextLabel = input('Next story')
  back = output<void>()
  next = output<void>()

  protected readonly lines = computed(() =>
    Array.from({ length: this.count() }, (_, i) => i <= this.at()),
  )
}

@Component({
  selector: 'gbt-story-head',
  template: `
    <ng-content select="[portrait]" />
    <span class="gbt-story-head__words">
      <strong>{{ name() }}</strong>
      <span>{{ when() }}</span>
    </span>
    <ng-content />
  `,
  styleUrl: './story-head.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class StoryHead {
  name = input.required<string>()
  when = input('')
}

@Component({
  selector: 'gbt-story-views',
  imports: [Avatar],
  template: `
    @for (person of people(); track person.name) {
      <span class="gbt-story-views__person" role="listitem">
        <gbt-avatar [name]="person.name" [src]="person.picture ?? null" size="sm" />
        <span>{{ person.name }}</span>
        <span class="gbt-story-views__when">{{ person.when }}</span>
      </span>
    } @empty {
      <span role="listitem">{{ empty() }}</span>
    }
  `,
  styleUrl: './story-views.scss',
  host: { role: 'list', '[attr.aria-label]': 'label()' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class StoryViews {
  label = input.required<string>()
  people = input<readonly { name: string; when: string; picture?: string }[]>([])
  empty = input('')
}

@Component({
  selector: 'gbt-story-reply',
  template: `<ng-content />`,
  styleUrl: './story-reply.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class StoryReply {}

@Component({
  selector: 'gbt-story-person',
  imports: [Icon],
  template: `
    <button
      type="button"
      class="gbt-story-person__open"
      [attr.aria-label]="label() || name()"
      (click)="opened.emit()"
    >
      <ng-content />
      <span class="gbt-story-person__name">{{ name() }}</span>
    </button>
    @if (addLabel()) {
      <button
        type="button"
        class="gbt-story-person__add"
        [attr.aria-label]="addLabel()"
        (click)="add.emit()"
      >
        <gbt-icon name="plus" />
      </button>
    }
  `,
  styleUrl: './story-person.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class StoryPerson {
  name = input.required<string>()
  label = input('')
  addLabel = input('')
  opened = output<void>()
  add = output<void>()
}
