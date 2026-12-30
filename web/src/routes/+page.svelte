<script lang="ts">
	import { createNote, listNotes } from '#lib/api/notes.ts';
	import type { NoteDto } from '#lib/api/generated/NoteDto.ts';
	import NoteForm from '#lib/notes/NoteForm.svelte';
	import NoteList from '#lib/notes/NoteList.svelte';
	import { onMount } from 'svelte';

	let notes = $state<NoteDto[]>([]);
	let loading = $state(true);
	let loadError = $state<string | undefined>(undefined);
	// Remounts the create form after a successful submit so it clears.
	let formKey = $state(0);

	async function load(): Promise<void> {
		loading = true;
		loadError = undefined;
		try {
			notes = await listNotes();
		} catch (cause) {
			loadError = cause instanceof Error ? cause.message : 'Could not load notes.';
		} finally {
			loading = false;
		}
	}

	onMount(load);

	async function handleCreate(values: { title: string; body: string }): Promise<void> {
		const created = await createNote(values);
		notes = [created, ...notes];
		formKey += 1;
	}
</script>

<svelte:head>
	<title>Notes</title>
</svelte:head>

<div class="flex flex-col gap-8">
	<section class="flex flex-col gap-4">
		<h1 class="text-2xl font-semibold tracking-tight">Notes</h1>
		{#key formKey}
			<NoteForm submitLabel="Create note" onsubmit={handleCreate} />
		{/key}
	</section>

	<section aria-label="Your notes">
		{#if loading}
			<p class="text-sm text-muted-foreground">Loading notes…</p>
		{:else if loadError}
			<p role="alert" class="text-sm text-destructive">{loadError}</p>
		{:else}
			<NoteList {notes} />
		{/if}
	</section>
</div>
