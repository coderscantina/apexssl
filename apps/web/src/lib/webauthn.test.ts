import { describe, expect, it } from 'vitest'

import {
  authenticationJson,
  creationOptions,
  deviceName,
  fromBase64Url,
  registrationJson,
  requestOptions,
  toBase64Url,
} from './webauthn'

const bytes = (...values: number[]) => new Uint8Array(values).buffer

describe('base64url', () => {
  it('round-trips bytes that need the url alphabet, without padding', () => {
    const value = bytes(0xfb, 0xff, 0xbf, 0x00, 0x01)
    const encoded = toBase64Url(value)
    expect(encoded).toBe('-_-_AAE')
    expect(new Uint8Array(fromBase64Url(encoded))).toEqual(new Uint8Array(value))
  })

  it('reads standard, padded base64 too', () => {
    expect(new Uint8Array(fromBase64Url('+/+/AAE='))).toEqual(new Uint8Array(bytes(0xfb, 0xff, 0xbf, 0x00, 0x01)))
  })
})

describe('ceremony options', () => {
  it('turns registration options into buffers and keeps the rest', () => {
    const options = creationOptions({
      publicKey: {
        rp: { name: 'ApexSSL', id: 'localhost' },
        user: { id: 'AQID', name: 'a@b.test', displayName: 'A' },
        challenge: 'BAUG',
        pubKeyCredParams: [{ type: 'public-key', alg: -7 }],
        excludeCredentials: [{ id: 'Bwg', type: 'public-key' }],
        authenticatorSelection: { residentKey: 'required', userVerification: 'required' },
      },
    })
    expect(new Uint8Array(options.publicKey?.challenge as ArrayBuffer)).toEqual(new Uint8Array([4, 5, 6]))
    expect(new Uint8Array(options.publicKey?.user.id as ArrayBuffer)).toEqual(new Uint8Array([1, 2, 3]))
    expect(new Uint8Array(options.publicKey?.excludeCredentials?.[0]?.id as ArrayBuffer)).toEqual(
      new Uint8Array([7, 8])
    )
    expect(options.publicKey?.authenticatorSelection?.residentKey).toBe('required')
  })

  it('drops conditional mediation from sign-in options', () => {
    const options = requestOptions({
      publicKey: { challenge: 'BAUG', rpId: 'localhost', allowCredentials: [], userVerification: 'required' },
      mediation: 'conditional',
    })
    expect(options).not.toHaveProperty('mediation')
    expect(options.publicKey?.rpId).toBe('localhost')
    expect(options.publicKey?.allowCredentials).toEqual([])
  })

  it('refuses options without a challenge', () => {
    expect(() => requestOptions({ publicKey: {} })).toThrow(TypeError)
    expect(() => creationOptions({ publicKey: { challenge: 'AA' } })).toThrow(TypeError)
  })
})

describe('credential JSON', () => {
  it('encodes a registration the way webauthn-rs reads it', () => {
    const json = registrationJson(
      {
        id: 'AQI',
        rawId: bytes(1, 2),
        type: 'public-key',
        getClientExtensionResults: () => ({ credProps: { rk: true } }),
      },
      { clientDataJSON: bytes(3), attestationObject: bytes(4), getTransports: () => ['internal'] }
    )
    expect(json).toEqual({
      id: 'AQI',
      rawId: 'AQI',
      type: 'public-key',
      response: { clientDataJSON: 'Aw', attestationObject: 'BA', transports: ['internal'] },
      extensions: { credProps: { rk: true } },
    })
  })

  it('encodes an assertion with its user handle', () => {
    const json = authenticationJson(
      { id: 'AQI', rawId: bytes(1, 2), type: 'public-key', getClientExtensionResults: () => ({}) },
      { clientDataJSON: bytes(3), authenticatorData: bytes(4), signature: bytes(5), userHandle: bytes(6) }
    )
    expect(json.response).toEqual({ clientDataJSON: 'Aw', authenticatorData: 'BA', signature: 'BQ', userHandle: 'Bg' })
  })
})

describe('deviceName', () => {
  it('names the device from the user agent', () => {
    expect(deviceName('Mozilla/5.0 (iPhone; CPU iPhone OS 18_0 like Mac OS X)')).toBe('iPhone')
    expect(deviceName('Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7)')).toBe('Mac')
    expect(deviceName('curl/8')).toBe('Passkey')
  })
})
