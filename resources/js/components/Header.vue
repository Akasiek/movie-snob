<script setup lang="ts">
import { Link, usePage } from '@inertiajs/vue3';

const page = usePage<{ name: string }>();
</script>

<template>
  <header class="border-b">
    <nav class="mx-auto flex h-14 max-w-5xl items-center gap-4 px-4">
      <Link href="/" class="font-heading text-2xl tracking-tight">{{ page.props.name }}</Link>
    </nav>
  </header>
</template>
