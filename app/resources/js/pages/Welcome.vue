<script setup lang="ts">
import HomeHero from '@/components/HomeHero.vue';
import MovieSection from '@/components/MovieSection.vue';
import RatingList from '@/components/RatingList.vue';
import TrendingList from '@/components/TrendingList.vue';
import type { Paginator, RatingCard } from '@/lib/ratings';
import type { MovieSummary } from '@/lib/tmdb';

defineProps<{
  trending: MovieSummary[];
  ratings: Paginator<RatingCard>;
}>();

const pageUrl = (page: number) => `/?page=${page}`;
</script>

<template>
  <HomeHero />

  <div class="grid gap-12 py-10 md:grid-cols-[minmax(0,1fr)_18rem]">
    <MovieSection v-if="trending.length" title="Trending this week" class="md:order-last md:self-start">
      <TrendingList :movies="trending" class="mt-2" />
    </MovieSection>

    <MovieSection title="Latest ratings">
      <RatingList :ratings="ratings" :page-url="pageUrl" show-movie show-user class="mt-2" />
    </MovieSection>
  </div>
</template>
