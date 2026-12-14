<script setup lang="ts">
import MovieSection from '@/components/MovieSection.vue';
import type { CastMember } from '@/lib/tmdb';

defineProps<{
  cast: CastMember[];
}>();
</script>

<template>
  <MovieSection title="Cast">
    <ul class="grid gap-1 sm:grid-cols-2">
      <li v-for="member in cast" :key="member.id">
        {{ member.name }}
        <span v-if="member.character" class="text-muted-foreground">as {{ member.character }}</span>
      </li>
    </ul>
  </MovieSection>
</template>
