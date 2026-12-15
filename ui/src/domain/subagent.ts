/** メインのエージェントが起動したサブエージェント。 */
export interface Subagent {
  id: string;
  name: string;
  status: 'running' | 'done' | 'failed';
  task: string;
  lastMessage: string;
}
