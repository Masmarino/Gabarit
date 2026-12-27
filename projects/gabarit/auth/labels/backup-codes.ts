export interface BackupCodesLabels {
  listLabel: string
  copy: string
  copied: string
  copyFailed: string
  download: string
  acknowledge: string
  fileName: string
  fileTitle: string
  fileNotice: string
}

export const DEFAULT_BACKUP_CODES_LABELS: Readonly<BackupCodesLabels> =
  Object.freeze<BackupCodesLabels>({
    listLabel: 'Backup codes',
    copy: 'Copy codes',
    copied: 'Codes copied',
    copyFailed: 'Copy failed, codes selected',
    download: 'Download',
    acknowledge: 'I have saved my backup codes',
    fileName: 'backup-codes.txt',
    fileTitle: 'Backup codes',
    fileNotice: 'Each code can only be used once. Keep them somewhere safe.',
  })
