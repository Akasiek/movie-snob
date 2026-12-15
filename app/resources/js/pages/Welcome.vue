<script setup lang="ts">
import PageHeading from '@/components/PageHeading.vue';
import RatingList from '@/components/RatingList.vue';
import type { Paginator, RatingCard } from '@/lib/ratings';

defineProps<{
  ratings: Paginator<RatingCard>;
}>();

const pageUrl = (page: number) => `/?page=${page}`;
</script>

<template>
  <div class="mx-auto grid max-w-3xl gap-10 py-6">
    <PageHeading title="Movie Snob" description="Latest ratings and reviews. Search for a movie above to rate it." />
    <RatingList :ratings="ratings" :page-url="pageUrl" show-movie show-user />
  </div>
</template>
