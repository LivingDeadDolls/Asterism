<script lang="ts">
  import { useApp } from '../../app/context';
  import FileNameDialog from '../explorer/FileNameDialog.svelte';
  import TrashFileDialog from '../explorer/TrashFileDialog.svelte';
  import CreateWorktreeDialog from '../sidebar/CreateWorktreeDialog.svelte';
  import MarkDoneDialog from '../sidebar/MarkDoneDialog.svelte';
  import NewTaskDialog from '../sidebar/NewTaskDialog.svelte';
  import NotGitDialog from '../sidebar/NotGitDialog.svelte';
  import RemoveProjectDialog from '../sidebar/RemoveProjectDialog.svelte';
  import CleanupDialog from '../taskinfo/CleanupDialog.svelte';
  import ConfirmCloseTabDialog from '../workspace/ConfirmCloseTabDialog.svelte';
  import LaunchersDialog from '../workspace/LaunchersDialog.svelte';
  import UpdateDialog from './UpdateDialog.svelte';

  /** コマンドが ui.dialog で頼んだダイアログを出す、画面に 1 つだけの場所。 */
  const { ui, tasks } = useApp();
  const close = () => (ui.dialog = null);
  const repo = (name: string) => tasks.repos.find((r) => r.name === name);
</script>

{#if ui.dialog}
  {@const d = ui.dialog}
  {#if d.kind === 'newTask' && repo(d.project)}
    <NewTaskDialog repo={repo(d.project)!} onClose={close} />
  {:else if d.kind === 'removeProject' && repo(d.project)}
    <RemoveProjectDialog repo={repo(d.project)!} onClose={close} />
  {:else if d.kind === 'notGit'}
    <NotGitDialog
      root={d.root}
      gitAvailable={tasks.gitAvailable}
      onAdd={async (initGit) => {
        const added = await tasks.addRepo(d.root, false);
        if (initGit) await tasks.initGit(added);
      }}
      onClose={close}
    />
  {:else if d.kind === 'markDone' && tasks.byId(d.task)}
    <MarkDoneDialog task={tasks.byId(d.task)!} status={d.status} preselect={d.preselect} onClose={close} />
  {:else if d.kind === 'cleanup' && tasks.byId(d.task)}
    <CleanupDialog task={tasks.byId(d.task)!} target={d.target} info={d.info} status={d.status} onDone={() => ui.worktreeEpoch++} onClose={close} />
  {:else if d.kind === 'closeTab'}
    <ConfirmCloseTabDialog title={d.title} reason={d.reason} onConfirm={d.confirm} onClose={close} />
  {:else if d.kind === 'launchers'}
    <LaunchersDialog onClose={close} />
  {:else if d.kind === 'createWorktree' && tasks.byId(d.task)}
    <CreateWorktreeDialog task={tasks.byId(d.task)!} onClose={close} />
  {:else if d.kind === 'explorerName' && tasks.byId(d.task)}
    <FileNameDialog task={tasks.byId(d.task)!} mode={d.mode} path={d.path} onClose={close} />
  {:else if d.kind === 'explorerTrash'}
    <TrashFileDialog path={d.path} onClose={close} />
  {:else if d.kind === 'update'}
    <UpdateDialog version={d.version} notes={d.notes} onClose={close} />
  {/if}
{/if}
