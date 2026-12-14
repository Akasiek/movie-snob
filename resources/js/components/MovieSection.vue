<script setup lang="ts">
defineProps<{
  title: string;
}>();
</script>

<template>
  <section class="grid gap-2 border-t pt-6">
    <h2 class="text-xs tracking-widest text-muted-foreground uppercase">{{ title }}</h2>
    <slot />
  </section>
</template>
