/** Codex に起動の引数で渡すフックを、確認済みとみなさせる印（Codex 自身に出させる）。 */
export interface CodexHookTrustPort {
  /** `hooks`（`-c` に渡すフックの定義）の `-c hooks.state=…` の値。出せなければ null（利用者が Codex で 1 回確認する） */
  trust(hooks: string): Promise<string | null>;
}
