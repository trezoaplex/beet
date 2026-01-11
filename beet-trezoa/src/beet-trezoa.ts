import { SupportedTypeDefinition } from '@trezoaplex-foundation/beet'
import { KeysExports, keysTypeMap, KeysTypeMapKey } from './keys'

export * from './keys'
export * from './gpa'

/**
 * @category TypeDefinition
 */
export type BeetTrezoaTypeMapKey = KeysTypeMapKey
/**
 * @category TypeDefinition
 */
export type BeetTrezoaExports = KeysExports

/**
 * Maps trezoa beet exports to metadata which describes in which package it
 * is defined as well as which TypeScript type is used to represent the
 * deserialized value in JavaScript.
 *
 * @category TypeDefinition
 */
export const supportedTypeMap: Record<
  BeetTrezoaTypeMapKey,
  SupportedTypeDefinition & {
    beet: BeetTrezoaExports
  }
> = keysTypeMap
