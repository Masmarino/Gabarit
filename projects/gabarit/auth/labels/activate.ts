import type { CommonFailureLabels } from './common'

export interface ActivateLabels extends CommonFailureLabels {
  heading: string
  intro: string
  introWithUsername: string
  username: string
  usernameHint: string
  usernameEmpty: string
  usernameInvalid: string
  usernameReserved: string
  usernameTaken: string
  password: string
  passwordHint: (minLength: number) => string
  confirmation: string
  showPassword: string
  hidePassword: string
  submit: string
  submitting: string
  signInPrompt: string
  successHeading: string
  successMessage: string
  invalidHeading: string
  invalidMessage: string
  signIn: string
  passwordEmpty: string
  passwordTooShort: (minLength: number) => string
  confirmationEmpty: string
  mismatch: string
  weakPassword: (minLength: number) => string
  failed: string
}

export const DEFAULT_ACTIVATE_LABELS: Readonly<ActivateLabels> = Object.freeze<ActivateLabels>({
  heading: 'Activate your account',
  intro:
    'Choose the password of your account. Two-factor authentication will be set up the first time you sign in.',
  introWithUsername:
    'Choose the username and the password of your account. Two-factor authentication will be set up the first time you sign in.',
  username: 'Username',
  usernameHint: '3 to 32 characters: letters, digits, - and _. Saved in lower case.',
  usernameEmpty: 'Enter a username',
  usernameInvalid: 'Start with a letter; 3 to 32 characters: letters, digits, - and _',
  usernameReserved: 'This username is not available',
  usernameTaken: 'This username is already in use',
  password: 'New password',
  passwordHint: (minLength) => `At least ${minLength} characters.`,
  confirmation: 'Confirm the password',
  showPassword: 'Show password',
  hidePassword: 'Hide password',
  submit: 'Activate my account',
  submitting: 'Activating',
  signInPrompt: 'Is your account already active?',
  successHeading: 'Your account is activated',
  successMessage:
    'You can now sign in. We will then guide you through protecting your account with two-factor authentication.',
  invalidHeading: 'This link does not work',
  invalidMessage:
    'This invitation link is invalid or has expired. Ask an administrator to send you a new one.',
  signIn: 'Sign in',
  passwordEmpty: 'Enter a password',
  passwordTooShort: (minLength) => `At least ${minLength} characters`,
  confirmationEmpty: 'Confirm your password',
  mismatch: 'The passwords do not match',
  weakPassword: (minLength) => `The password must be at least ${minLength} characters long`,
  failed: 'Activation failed, try again.',
  tooManyAttempts: 'Too many attempts, try again in a few minutes',
})
