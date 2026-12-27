import {
  type Meta,
  type StoryObj,
  componentWrapperDecorator,
  moduleMetadata,
} from '@storybook/angular-vite'
import { expect, userEvent, waitFor, within } from 'storybook/test'
import { darkTheme } from '../../.storybook/preview'
import {
  OTPAUTH_URL,
  SECRET,
  atPhoneWidth,
  rendered,
  storyQrRenderer,
} from '../../auth/testing/auth-story-helpers'
import { TOTP_QR_RENDERER, TotpQr, type TotpQrRenderer } from './totp-qr'

const withRenderer = (render: TotpQrRenderer = storyQrRenderer) =>
  moduleMetadata({ providers: [{ provide: TOTP_QR_RENDERER, useValue: render }] })

const inColumn = componentWrapperDecorator(
  (story) =>
    `<div style="max-width: 26rem; padding: 1rem; background: var(--bg-principal);">${story}</div>`,
)

const meta: Meta<TotpQr> = {
  title: 'Molecules/TotpQr',
  component: TotpQr,
  tags: ['autodocs'],
  decorators: [inColumn],
  args: { otpauthUrl: OTPAUTH_URL, secret: SECRET },
}

export default meta
type Story = StoryObj<TotpQr>

const qrDrawn = async ({ canvasElement }: { canvasElement: HTMLElement }) => {
  await rendered(canvasElement, '.gbt-totp-qr__frame img')
}

export const Default: Story = {
  decorators: [withRenderer()],
  play: qrDrawn,
}

export const QrUnavailable: Story = {
  decorators: [withRenderer(() => Promise.reject(new Error('the payload exceeds a QR capacity')))],
  play: async ({ canvasElement }) => {
    const fallback = await rendered(canvasElement, '.gbt-totp-qr__fallback')
    await expect(fallback).toHaveTextContent('The QR code could not be displayed')
    await expect(canvasElement.querySelector('.gbt-totp-qr__frame')).toBeNull()
  },
}

export const NoRenderer: Story = {
  play: QrUnavailable.play,
}

export const Drawing: Story = {
  decorators: [withRenderer(() => new Promise<string>(() => undefined))],
  play: async ({ canvasElement }) => {
    const frame = await rendered(canvasElement, '.gbt-totp-qr__frame')
    await expect(frame).toHaveAttribute('aria-busy', 'true')
  },
}

// Storybook's clicks carry no user activation, which the real clipboard may refuse.
function stubClipboard(writeText: () => Promise<void>): () => void {
  const nav = navigator as unknown as Record<string, unknown>
  const doc = document as unknown as Record<string, unknown>
  const clipboard = Object.getOwnPropertyDescriptor(nav, 'clipboard')
  const exec = Object.getOwnPropertyDescriptor(doc, 'execCommand')
  Object.defineProperty(nav, 'clipboard', { value: { writeText }, configurable: true })
  Object.defineProperty(doc, 'execCommand', { value: () => false, configurable: true })
  return () => {
    if (clipboard) Object.defineProperty(nav, 'clipboard', clipboard)
    else Reflect.deleteProperty(nav, 'clipboard')
    if (exec) Object.defineProperty(doc, 'execCommand', exec)
    else Reflect.deleteProperty(doc, 'execCommand')
  }
}

const statusSays = (canvasElement: HTMLElement, text: string) =>
  waitFor(() => {
    const status = canvasElement.querySelector('gbt-copy-field [role="status"]')
    if (status?.textContent?.trim() !== text) throw new Error(`status is not "${text}" yet`)
  })

export const SecretCopied: Story = {
  decorators: [withRenderer()],
  beforeEach: () => stubClipboard(() => Promise.resolve()),
  play: async ({ canvasElement }) => {
    await userEvent.click(
      await within(canvasElement).findByRole('button', { name: 'Copy the setup key' }),
    )
    await statusSays(canvasElement, 'Copied')
  },
}

export const SecretCopyFailed: Story = {
  decorators: [withRenderer()],
  beforeEach: () => stubClipboard(() => Promise.reject(new Error('refused'))),
  play: async ({ canvasElement }) => {
    await userEvent.click(
      await within(canvasElement).findByRole('button', { name: 'Copy the setup key' }),
    )
    await statusSays(canvasElement, 'Copy failed, key selected')
  },
}

export const Dark: Story = {
  decorators: [darkTheme, withRenderer()],
  play: qrDrawn,
}

export const Phone: Story = {
  decorators: [atPhoneWidth, withRenderer()],
  play: async ({ canvasElement }) => {
    await qrDrawn({ canvasElement })
    const doc = canvasElement.ownerDocument.documentElement
    await expect(doc.scrollWidth).toBeLessThanOrEqual(doc.clientWidth)
  },
}

export const Localised: Story = {
  decorators: [withRenderer()],
  args: {
    labels: {
      fallback:
        "Le QR code n'a pas pu être affiché : saisissez la clé ci-dessous dans votre application.",
      imageAlt: "QR code à scanner avec votre application d'authentification",
      secretLabel: 'Ou saisissez cette clé dans votre application',
      fallbackSecretLabel: 'Clé de configuration',
      copyLabel: 'Copier la clé de configuration',
      copied: 'Copié',
      copyFailed: 'Copie impossible, clé sélectionnée',
    },
  },
  play: async ({ canvasElement }) => {
    await within(canvasElement).findByRole('img', {
      name: "QR code à scanner avec votre application d'authentification",
    })
    await expect(
      within(canvasElement).getByRole('button', { name: 'Copier la clé de configuration' }),
    ).toBeVisible()
  },
}
