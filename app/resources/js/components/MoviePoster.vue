<script setup lang="ts">
import { ref } from 'vue';
import { type PosterSize, posterUrl } from '@/lib/tmdb';

defineProps<{
  path: string | null;
  title: string;
  size?: PosterSize;
}>();

const loaded = ref(false);
</script>

<template>
  <div class="relative aspect-[2/3] w-full overflow-hidden border bg-muted">
    <template v-if="path">
      <img
        :src="posterUrl(path, 'w92')!"
        alt=""
        aria-hidden="true"
        class="absolute inset-0 size-full scale-110 object-cover blur-md"
      />
      <img
        :src="posterUrl(path, size)!"
        :alt="`Poster for ${title}`"
        loading="lazy"
        class="relative size-full object-cover transition-opacity duration-500"
        :class="loaded ? 'opacity-100' : 'opacity-0'"
        @load="loaded = true"
      />
    </template>
  </div>
</template>
