<script setup lang="ts">
import MovieGrid from '@/components/MovieGrid.vue';
import PageHeading from '@/components/PageHeading.vue';
import Pagination from '@/components/Pagination.vue';
import type { SearchResults } from '@/lib/tmdb';

const props = defineProps<{
  search: { q: string; page: number };
  results: SearchResults | null;
}>();

const pageUrl = (page: number) => `/movies?q=${encodeURIComponent(props.search.q)}&page=${page}`;
</script>

<template>
  <div class="grid gap-10 py-6">
    <PageHeading
      :title="search.q ? `“${search.q}”` : 'Search'"
      :description="results ? `${results.total_results} movies` : 'Type a title in the search box above.'"
    />

    <template v-if="results">
      <MovieGrid :movies="results.results" />
      <Pagination :page="results.page" :total-pages="results.total_pages" :page-url="pageUrl" />
    </template>
  </div>
</template>
