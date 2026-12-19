/** 新しいタスクで最初に選んでおくエージェント: 既定（agents.default）が起動できればそれ、止めてあれば起動できる最初のもの。どれも起動できなければ null */
export function initialAgent(profiles: Record<string, { enabled?: boolean }>, preferred: string | null | undefined): string | null {
  if (preferred && Object.hasOwn(profiles, preferred) && profiles[preferred].enabled) return preferred;
  return Object.entries(profiles).find(([, p]) => p.enabled)?.[0] ?? null;
}
