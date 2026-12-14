<script setup lang="ts">
import { backdropUrl } from '@/lib/tmdb';

defineProps<{
  path: string;
}>();
</script>

<template>
  <div aria-hidden="true" class="pointer-events-none absolute inset-x-0 top-0 -z-10 h-[36rem]">
    <img :src="backdropUrl(path)!" alt="" class="size-full object-cover opacity-25" />
    <div class="absolute inset-0 bg-gradient-to-b from-transparent to-background" />
  </div>
</template>
