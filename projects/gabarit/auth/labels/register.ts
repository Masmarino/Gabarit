import type { CommonFailureLabels } from './common'

export interface RegisterLabels extends CommonFailureLabels {
  heading: string
  intro: string
  enrollmentHeading: string
  loading: string
  closedHeading: string
  closedMessage: string
  signIn: string
  createdHeading: string
  createdMessage: string
  enrollmentExpired: string
  createdName: string
  username: string
  usernameHint: string
  email: string
  password: string
  passwordHint: (minLength: number) => string
  showPassword: string
  hidePassword: string
  submit: string
  submitting: string
  signInPrompt: string
  usernameEmpty: string
  usernameInvalid: string
  emailEmpty: string
  emailInvalid: string
  passwordEmpty: string
  passwordTooShort: (minLength: number) => string
  invalid: string
  reserved: string
  taken: string
  failed: string
}

export const DEFAULT_REGISTER_LABELS: Readonly<RegisterLabels> = Object.freeze<RegisterLabels>({
  heading: 'Create an account',
  intro: 'Create your account to get started.',
  enrollmentHeading: 'Two-factor authentication',
  loading: 'Loading',
  closedHeading: 'Registration is closed',
  closedMessage:
    'This instance does not accept open registration. Ask an administrator for an invitation: you will receive a link by email to activate your account.',
  signIn: 'Sign in',
  createdHeading: 'Your account has been created',
  createdMessage:
    'Sign in with your password to finish setting up two-factor authentication, required before you start.',
  enrollmentExpired: 'The setup has expired. ',
  createdName: 'Your username:',
  username: 'Username',
  usernameHint: '3 to 32 characters: letters, digits, - and _. Saved in lower case.',
  email: 'Email address',
  password: 'Password',
  passwordHint: (minLength) => `At least ${minLength} characters.`,
  showPassword: 'Show password',
  hidePassword: 'Hide password',
  submit: 'Create my account',
  submitting: 'Creating the account',
  signInPrompt: 'Already have an account?',
  usernameEmpty: 'Enter a username',
  usernameInvalid: 'Start with a letter; 3 to 32 characters: letters, digits, - and _',
  emailEmpty: 'Enter your email address',
  emailInvalid: 'Enter a valid email address, for example name@example.com',
  passwordEmpty: 'Enter a password',
  passwordTooShort: (minLength) => `At least ${minLength} characters`,
  invalid: 'Check the fields',
  reserved: 'This username is not available',
  taken: 'This username or email address is already in use',
  failed: 'The account could not be created, try again.',
  tooManyAttempts: 'Too many attempts, try again in a few minutes',
})
