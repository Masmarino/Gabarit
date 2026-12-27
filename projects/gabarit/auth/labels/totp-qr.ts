export interface TotpQrLabels {
  fallback: string
  imageAlt: string
  secretLabel: string
  fallbackSecretLabel: string
  copyLabel: string
  copied: string
  copyFailed: string
}

export const DEFAULT_TOTP_QR_LABELS: Readonly<TotpQrLabels> = Object.freeze<TotpQrLabels>({
  fallback: 'The QR code could not be displayed: enter the key below in your app.',
  imageAlt: 'QR code to scan with your authenticator app',
  secretLabel: 'Or enter this key in your app',
  fallbackSecretLabel: 'Setup key',
  copyLabel: 'Copy the setup key',
  copied: 'Copied',
  copyFailed: 'Copy failed, key selected',
})
