/** 生成型は既定値のある項目が省略可になっている。解決済みの設定では全項目が埋まる。 */
export type Resolved<T> = T extends (infer U)[]
  ? Resolved<U>[]
  : T extends object
    ? { [K in keyof T]-?: Resolved<NonNullable<T[K]>> | (null extends T[K] ? null : never) }
    : T;
