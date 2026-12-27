import type { Decorator, Preview } from '@storybook/angular-vite'

interface Look {
  'data-theme'?: 'dark'
  'data-ambiance'?: 'black' | 'aurore' | 'dore'
  'data-ground-accent'?: 'none'
}

const LOOKS: Record<string, Look> = {
  light: {},
  dark: { 'data-theme': 'dark' },
  black: { 'data-theme': 'dark', 'data-ambiance': 'black' },
}

const LOOK_ATTRIBUTES = ['data-theme', 'data-ambiance', 'data-ground-accent'] as const

function applyLook(look: Look): void {
  for (const name of LOOK_ATTRIBUTES) {
    const value = look[name]
    if (value) {
      document.documentElement.setAttribute(name, value)
    } else {
      document.documentElement.removeAttribute(name)
    }
  }
}

const withLook =
  (look: Look): Decorator =>
  (story) => {
    applyLook(look)
    return story()
  }

export const darkTheme = withLook({ 'data-theme': 'dark' })
export const auroreAmbiance = withLook({ 'data-theme': 'dark', 'data-ambiance': 'aurore' })
export const doreAmbiance = withLook({ 'data-theme': 'dark', 'data-ambiance': 'dore' })
export const doreWithoutAccent = withLook({
  'data-theme': 'dark',
  'data-ambiance': 'dore',
  'data-ground-accent': 'none',
})

/** The toolbar's choice; a story with a look of its own applies it after this one. */
const toolbarTheme: Decorator = (story, { globals }) => {
  applyLook(LOOKS[globals['theme']] ?? LOOKS['light'])
  return story()
}

const preview: Preview = {
  decorators: [toolbarTheme],
  globalTypes: {
    theme: {
      description: 'Theme of the components',
      toolbar: {
        title: 'Theme',
        icon: 'contrast',
        items: [
          { value: 'light', title: 'Light' },
          { value: 'dark', title: 'Dark' },
          { value: 'black', title: 'Black' },
        ],
        dynamicTitle: true,
      },
    },
  },
  initialGlobals: { theme: 'light' },
  parameters: {
    controls: { expanded: true },
    options: {
      storySort: {
        method: 'alphabetical',
        order: ['Foundations', 'Atoms', 'Molecules', 'Organisms', 'Layouts', 'Pages'],
      },
    },
    backgrounds: { disable: true },
  },
}

export default preview
