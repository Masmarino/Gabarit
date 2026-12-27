import { EMPTY, type Observable, catchError, from, map, switchMap, throwError } from 'rxjs'
import type { PasskeyChallenge } from '../ports/auth.port'

export interface PasskeyCeremonySteps<T> {
  start: Observable<PasskeyChallenge>
  /** Opens the browser's prompt. */
  prompt: (publicKey: unknown) => Promise<unknown>
  finish: (challengeId: string, credential: unknown) => Observable<T>
}

/** One passkey ceremony at a time: an abandoned one neither prompts, finishes nor fails. */
export class PasskeyCeremony {
  private current = 0

  abandon(): void {
    this.current++
  }

  /** `abandoned` tells a finish the server had already accepted when the ceremony was left. */
  run<T>(steps: PasskeyCeremonySteps<T>): Observable<{ result: T; abandoned: boolean }> {
    const attempt = ++this.current
    const abandoned = () => attempt !== this.current
    return steps.start.pipe(
      switchMap(({ challengeId, publicKey }) =>
        abandoned()
          ? EMPTY
          : from(steps.prompt(publicKey)).pipe(
              switchMap((credential) =>
                abandoned() ? EMPTY : steps.finish(challengeId, credential),
              ),
            ),
      ),
      map((result) => ({ result, abandoned: abandoned() })),
      catchError((err: unknown) => (abandoned() ? EMPTY : throwError(() => err))),
    )
  }
}
