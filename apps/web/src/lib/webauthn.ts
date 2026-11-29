/**
 * Passkey ceremonies in the browser. The server speaks the JSON `webauthn-rs` produces, with
 * binary fields as base64url strings; `navigator.credentials` wants and answers ArrayBuffers.
 * This module is the only place that converts between the two, so pages hand it the `options`
 * of a `Ceremony` and get back the `credential` for the matching `finish` call.
 */

type Bytes = ArrayBuffer | ArrayBufferView

const bytesOf = (value: Bytes): Uint8Array =>
  value instanceof ArrayBuffer ? new Uint8Array(value) : new Uint8Array(value.buffer, value.byteOffset, value.byteLength)

/** Unpadded base64url, as `webauthn-rs` writes it. */
export function toBase64Url(value: Bytes): string {
  let binary = ''
  for (const byte of bytesOf(value)) binary += String.fromCharCode(byte)
  return btoa(binary).replaceAll('+', '-').replaceAll('/', '_').replace(/=+$/, '')
}

/** Reads base64url or standard base64, padded or not. */
export function fromBase64Url(value: string): ArrayBuffer {
  const base64 = value.replaceAll('-', '+').replaceAll('_', '/')
  const binary = atob(base64.padEnd(base64.length + ((4 - (base64.length % 4)) % 4), '='))
  const bytes = new Uint8Array(binary.length)
  for (let i = 0; i < binary.length; i++) bytes[i] = binary.charCodeAt(i)
  return bytes.buffer
}

interface DescriptorJson {
  id: string
  type: PublicKeyCredentialType
  transports?: AuthenticatorTransport[]
}

type CreationJson = Omit<PublicKeyCredentialCreationOptions, 'challenge' | 'user' | 'excludeCredentials'> & {
  challenge: string
  user: Omit<PublicKeyCredentialUserEntity, 'id'> & { id: string }
  excludeCredentials?: DescriptorJson[]
}

type RequestJson = Omit<PublicKeyCredentialRequestOptions, 'challenge' | 'allowCredentials'> & {
  challenge: string
  allowCredentials?: DescriptorJson[]
}

const isRecord = (value: unknown): value is Record<string, unknown> => typeof value === 'object' && value !== null

/** The `publicKey` member of a ceremony's options, checked for the fields this module converts. */
function publicKeyOf(options: object, kind: 'create' | 'get'): Record<string, unknown> {
  const publicKey = 'publicKey' in options ? options.publicKey : undefined
  const valid =
    isRecord(publicKey) &&
    typeof publicKey.challenge === 'string' &&
    (kind === 'get' || (isRecord(publicKey.user) && typeof publicKey.user.id === 'string'))
  if (!valid) throw new TypeError(`The server sent passkey options without a usable publicKey (${kind})`)
  return publicKey
}

const descriptors = (list: DescriptorJson[] | undefined): PublicKeyCredentialDescriptor[] | undefined =>
  list?.map((descriptor) => ({ ...descriptor, id: fromBase64Url(descriptor.id) }))

/** Options for `navigator.credentials.create`. */
export function creationOptions(options: object): CredentialCreationOptions {
  // Checked above: the fields converted below are present and strings.
  const json = publicKeyOf(options, 'create') as CreationJson
  return {
    publicKey: {
      ...json,
      challenge: fromBase64Url(json.challenge),
      user: { ...json.user, id: fromBase64Url(json.user.id) },
      excludeCredentials: descriptors(json.excludeCredentials),
    },
  }
}

/**
 * Options for `navigator.credentials.get`, for a sign-in started by a button. The server adds
 * `mediation: "conditional"` for autofill sign-in, which would make the browser wait for a field
 * instead of showing its passkey prompt, so it is dropped here.
 */
export function requestOptions(options: object): CredentialRequestOptions {
  const json = publicKeyOf(options, 'get') as RequestJson
  return {
    publicKey: {
      ...json,
      challenge: fromBase64Url(json.challenge),
      allowCredentials: descriptors(json.allowCredentials),
    },
  }
}

/** The parts of a `PublicKeyCredential` the server reads. Structural, so tests can pass fakes. */
type Credential = Pick<PublicKeyCredential, 'id' | 'rawId' | 'type' | 'getClientExtensionResults'>

type AttestationResponse = Pick<AuthenticatorAttestationResponse, 'clientDataJSON' | 'attestationObject'> &
  Partial<Pick<AuthenticatorAttestationResponse, 'getTransports'>>

type AssertionResponse = Pick<
  AuthenticatorAssertionResponse,
  'clientDataJSON' | 'authenticatorData' | 'signature' | 'userHandle'
>

export function registrationJson(credential: Credential, response: AttestationResponse) {
  return {
    id: credential.id,
    rawId: toBase64Url(credential.rawId),
    type: credential.type,
    response: {
      clientDataJSON: toBase64Url(response.clientDataJSON),
      attestationObject: toBase64Url(response.attestationObject),
      transports: response.getTransports?.(),
    },
    extensions: credential.getClientExtensionResults(),
  }
}

export function authenticationJson(credential: Credential, response: AssertionResponse) {
  const { userHandle } = response
  return {
    id: credential.id,
    rawId: toBase64Url(credential.rawId),
    type: credential.type,
    response: {
      clientDataJSON: toBase64Url(response.clientDataJSON),
      authenticatorData: toBase64Url(response.authenticatorData),
      signature: toBase64Url(response.signature),
      userHandle: userHandle ? toBase64Url(userHandle) : null,
    },
    extensions: credential.getClientExtensionResults(),
  }
}

/**
 * Why a ceremony ended in the browser. `cancelled` covers the person closing the prompt and the
 * browser's timeout, which it reports the same way. `exists` is a passkey this authenticator
 * already holds for the account.
 */
export type PasskeyProblem = 'cancelled' | 'exists' | 'unsupported'

export class PasskeyError extends Error {
  constructor(
    readonly problem: PasskeyProblem,
    cause?: unknown
  ) {
    super(`Passkey ceremony ended: ${problem}`, { cause })
    this.name = 'PasskeyError'
  }
}

function browserProblem(error: unknown): never {
  if (error instanceof DOMException) {
    if (error.name === 'NotAllowedError' || error.name === 'AbortError') throw new PasskeyError('cancelled', error)
    if (error.name === 'InvalidStateError') throw new PasskeyError('exists', error)
    if (error.name === 'NotSupportedError' || error.name === 'SecurityError')
      throw new PasskeyError('unsupported', error)
  }
  throw error
}

function ensureSupported(): void {
  if (typeof PublicKeyCredential === 'undefined' || !navigator.credentials) throw new PasskeyError('unsupported')
}

/** Registers a passkey and answers the `credential` for a registration `finish` call. */
export async function createPasskey(options: object) {
  ensureSupported()
  const credential = await navigator.credentials.create(creationOptions(options)).catch(browserProblem)
  if (!(credential instanceof PublicKeyCredential && credential.response instanceof AuthenticatorAttestationResponse))
    throw new PasskeyError('cancelled')
  return registrationJson(credential, credential.response)
}

/** Asks for any passkey of this site and answers the `credential` for `session/finish`. */
export async function getPasskey(options: object) {
  ensureSupported()
  const credential = await navigator.credentials.get(requestOptions(options)).catch(browserProblem)
  if (!(credential instanceof PublicKeyCredential && credential.response instanceof AuthenticatorAssertionResponse))
    throw new PasskeyError('cancelled')
  return authenticationJson(credential, credential.response)
}

/** A first name for a new passkey, from the device it is made on. People can rename it later. */
export function deviceName(userAgent: string = navigator.userAgent): string {
  const devices: [RegExp, string][] = [
    [/iPhone/, 'iPhone'],
    [/iPad/, 'iPad'],
    [/Android/, 'Android'],
    [/Mac OS X|Macintosh/, 'Mac'],
    [/Windows/, 'Windows'],
    [/CrOS/, 'Chromebook'],
    [/Linux/, 'Linux'],
  ]
  return devices.find(([pattern]) => pattern.test(userAgent))?.[1] ?? 'Passkey'
}
