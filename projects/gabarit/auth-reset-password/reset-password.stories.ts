import { type Meta, type StoryObj, moduleMetadata } from '@storybook/angular-vite'
import { NEVER } from 'rxjs'
import { expect, userEvent, waitFor, within } from 'storybook/test'
import { darkTheme } from '../.storybook/preview'
import { Button } from '../button/button'
import type { ResetPasswordLabels } from '../auth/auth-labels'
import { AuthFooterLink } from '../auth/auth-footer/auth-footer'
import { MIN_PASSWORD_LENGTH } from '../auth/shared/account-rules'
import {
  PASSWORD,
  STORY_LOGO,
  atPhoneWidth,
  expectPanelLayout,
  later,
  portError,
  storyAuthPort,
  withAuthPort,
} from '../auth/testing/auth-story-helpers'
import { AuthResetPassword } from './reset-password'

const TOKEN = 'ab12'.repeat(16)
const expectLayout = expectPanelLayout()

const page = (linkText = 'Sign in') => `
  <gbt-auth-reset-password [token]="token" [labels]="labels" [minPasswordLength]="minPasswordLength">
    ${STORY_LOGO}
    <a gbtButton variant="link" gbtAuthFooterLink href="/login" (click)="$event.preventDefault()">${linkText}</a>
  </gbt-auth-reset-password>`

async function fillAndSubmit(canvasElement: HTMLElement, confirmation = PASSWORD) {
  const canvas = within(canvasElement)
  await userEvent.type(await canvas.findByLabelText('New password'), PASSWORD)
  await userEvent.type(canvas.getByLabelText('Confirm the new password'), confirmation)
  await userEvent.click(canvas.getByRole('button', { name: 'Set new password' }))
  return canvas
}

const meta: Meta<AuthResetPassword> = {
  title: 'Pages/AuthResetPassword',
  component: AuthResetPassword,
  tags: ['autodocs'],
  parameters: { layout: 'fullscreen' },
  decorators: [moduleMetadata({ imports: [Button, AuthFooterLink] })],
  args: { token: TOKEN, labels: {}, minPasswordLength: MIN_PASSWORD_LENGTH },
  render: (args) => ({ props: args, template: page() }),
}

export default meta
type Story = StoryObj<AuthResetPassword>

export const Default: Story = {
  decorators: [withAuthPort(storyAuthPort({ resetPassword: () => NEVER }))],
  play: async (context) => {
    const canvas = within(context.canvasElement)
    await waitFor(() => expect(canvas.getByLabelText('New password')).toHaveFocus())
    await expect(canvas.getByText('At least 8 characters.')).toBeVisible()
    await expectLayout(context)
  },
}

export const Mismatch: Story = {
  decorators: [withAuthPort(storyAuthPort({ resetPassword: () => NEVER }))],
  play: async (context) => {
    const canvas = await fillAndSubmit(context.canvasElement, `${PASSWORD}z`)
    await expect(await canvas.findByText('The passwords do not match')).toBeVisible()
    await waitFor(() => expect(canvas.getByLabelText('Confirm the new password')).toHaveFocus())
    await expectLayout(context)
  },
}

export const Success: Story = {
  decorators: [withAuthPort(storyAuthPort())],
  play: async (context) => {
    const canvas = await fillAndSubmit(context.canvasElement)
    await expect(
      await canvas.findByRole('heading', { name: 'Your password has been changed' }),
    ).toBeVisible()
    await waitFor(() =>
      expect(canvas.getByRole('heading', { name: 'Your password has been changed' })).toHaveFocus(),
    )
    await expect(canvas.getByRole('button', { name: 'Sign in' })).toBeVisible()
    await expectLayout(context)
  },
}

export const InvalidLink: Story = {
  args: { token: null },
  decorators: [withAuthPort(storyAuthPort({ resetPassword: () => NEVER }))],
  play: async (context) => {
    const canvas = within(context.canvasElement)
    await expect(
      await canvas.findByRole('heading', { name: 'This link does not work' }),
    ).toBeVisible()
    await expect(
      canvas.getByText(/This password reset link is invalid or has expired/),
    ).toBeVisible()
    await expect(canvas.queryByLabelText('New password')).toBeNull()
    await expectLayout(context)
  },
}

export const ExpiredLink: Story = {
  decorators: [
    withAuthPort(
      storyAuthPort({
        resetPassword: () => later(() => portError(400, 'invalid or expired password reset link')),
      }),
    ),
  ],
  play: async (context) => {
    const canvas = await fillAndSubmit(context.canvasElement)
    await expect(
      await canvas.findByRole('heading', { name: 'This link does not work' }),
    ).toBeVisible()
    await expectLayout(context)
  },
}

export const WeakPassword: Story = {
  decorators: [
    withAuthPort(
      storyAuthPort({
        resetPassword: () => later(() => portError(400, 'password must be at least 8 characters')),
      }),
    ),
  ],
  play: async (context) => {
    const canvas = await fillAndSubmit(context.canvasElement)
    await expect(await canvas.findByRole('alert')).toHaveTextContent(
      'The password must be at least 8 characters long',
    )
    await waitFor(() => expect(canvas.getByLabelText('New password')).toHaveFocus())
    await expectLayout(context)
  },
}

export const RateLimited: Story = {
  decorators: [
    withAuthPort(
      storyAuthPort({
        resetPassword: () => later(() => portError(429, 'too many attempts, try again later')),
      }),
    ),
  ],
  play: async (context) => {
    const canvas = await fillAndSubmit(context.canvasElement)
    await expect(await canvas.findByRole('alert')).toHaveTextContent(
      'Too many attempts, try again in a few minutes',
    )
    await expectLayout(context)
  },
}

export const Submitting: Story = {
  decorators: [withAuthPort(storyAuthPort({ resetPassword: () => NEVER }))],
  play: async (context) => {
    await fillAndSubmit(context.canvasElement)
    await waitFor(() =>
      expect(context.canvasElement.querySelector('.gbt-auth-panel__submit button')).toBeDisabled(),
    )
    await expectLayout(context)
  },
}

export const Dark: Story = {
  decorators: [darkTheme, withAuthPort(storyAuthPort({ resetPassword: () => NEVER }))],
  play: async (context) => {
    const canvas = within(context.canvasElement)
    await waitFor(() => expect(canvas.getByLabelText('New password')).toHaveFocus())
    await expectLayout(context)
  },
}

export const DarkInvalidLink: Story = {
  args: { token: null },
  decorators: [darkTheme, withAuthPort(storyAuthPort({ resetPassword: () => NEVER }))],
  play: async (context) => {
    const canvas = within(context.canvasElement)
    await expect(
      await canvas.findByRole('heading', { name: 'This link does not work' }),
    ).toBeVisible()
    await expectLayout(context)
  },
}

export const Phone: Story = {
  decorators: [withAuthPort(storyAuthPort({ resetPassword: () => NEVER })), atPhoneWidth],
  play: async (context) => {
    const canvas = within(context.canvasElement)
    await waitFor(() => expect(canvas.getByLabelText('New password')).toHaveFocus())
    await expectLayout(context)
  },
}

const FRENCH: Partial<ResetPasswordLabels> = {
  heading: 'Choisissez un nouveau mot de passe',
  intro:
    'Un administrateur a réinitialisé le mot de passe de votre compte. Choisissez-en un nouveau pour vous reconnecter.',
  password: 'Nouveau mot de passe',
  passwordHint: (minLength) => `Au moins ${minLength} caractères.`,
  confirmation: 'Confirmez le nouveau mot de passe',
  showPassword: 'Afficher le mot de passe',
  hidePassword: 'Masquer le mot de passe',
  submit: 'Enregistrer le mot de passe',
  submitting: 'Enregistrement en cours',
  signInPrompt: 'Nouveau mot de passe déjà choisi ?',
  successHeading: 'Votre mot de passe a été modifié',
  successMessage: 'Vous pouvez maintenant vous connecter avec votre nouveau mot de passe.',
  invalidHeading: 'Ce lien ne fonctionne pas',
  invalidMessage:
    'Ce lien de réinitialisation est invalide ou a expiré. Demandez à un administrateur de vous en envoyer un nouveau.',
  signIn: 'Se connecter',
  passwordEmpty: 'Saisissez un nouveau mot de passe',
  passwordTooShort: (minLength) => `Au moins ${minLength} caractères`,
  confirmationEmpty: 'Confirmez votre nouveau mot de passe',
  mismatch: 'Les mots de passe ne correspondent pas',
  weakPassword: (minLength) => `Le mot de passe doit comporter au moins ${minLength} caractères`,
  failed: "Le nouveau mot de passe n'a pas pu être enregistré, réessayez.",
  tooManyAttempts: 'Trop de tentatives, réessayez dans quelques minutes',
}

export const Localised: Story = {
  args: { labels: FRENCH },
  decorators: [withAuthPort(storyAuthPort({ resetPassword: () => NEVER }))],
  render: (args) => ({ props: args, template: page('Se connecter') }),
  play: async (context) => {
    const canvas = within(context.canvasElement)
    await expect(
      await canvas.findByRole('heading', { name: 'Choisissez un nouveau mot de passe' }),
    ).toBeVisible()
    await waitFor(() => expect(canvas.getByLabelText('Nouveau mot de passe')).toHaveFocus())
    await userEvent.click(canvas.getByRole('button', { name: 'Enregistrer le mot de passe' }))
    await expect(await canvas.findByText('Saisissez un nouveau mot de passe')).toBeVisible()
    await expect(canvas.getByText('Confirmez votre nouveau mot de passe')).toBeVisible()
    await expect(canvas.getByText('Nouveau mot de passe déjà choisi ?')).toBeVisible()
    await expectLayout(context)
  },
}
