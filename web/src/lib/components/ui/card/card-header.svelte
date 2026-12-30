<script lang="ts">
	import { cn } from '#lib/utils.ts';
	import type { HTMLAttributes } from 'svelte/elements';

	let { class: className, children, ...restProps }: HTMLAttributes<HTMLDivElement> = $props();
</script>

<div
	data-slot="card-header"
	class={cn('grid auto-rows-min grid-rows-[auto_auto] items-start gap-1.5 px-6', className)}
	{...restProps}
>
	{@render children?.()}
</div>
