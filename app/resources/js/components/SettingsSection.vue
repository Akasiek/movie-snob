<script setup lang="ts">
defineProps<{
  title: string;
  description: string;
}>();
</script>

<template>
  <section class="grid gap-6 border-t py-10 md:grid-cols-[1fr_2fr] md:gap-12">
    <header class="grid content-start gap-2">
      <h2 class="font-heading text-3xl tracking-tight">{{ title }}</h2>
      <p class="text-sm text-muted-foreground">{{ description }}</p>
    </header>

    <slot />
  </section>
</template>
