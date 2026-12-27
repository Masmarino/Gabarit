import type { StoryObj } from '@storybook/angular-vite'

/** What a story's `render` receives for the component `T`. */
export type StoryArgs<T> = Parameters<NonNullable<StoryObj<T>['render']>>[0]
