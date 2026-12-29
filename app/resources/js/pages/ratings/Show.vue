<script setup lang="ts">
import { Link, usePage } from '@inertiajs/vue3';
import CommentForm from '@/components/CommentForm.vue';
import CommentItem from '@/components/CommentItem.vue';
import LikeButton from '@/components/LikeButton.vue';
import MoviePoster from '@/components/MoviePoster.vue';
import MovieSection from '@/components/MovieSection.vue';
import SpoilerReview from '@/components/SpoilerReview.vue';
import StarScore from '@/components/StarScore.vue';
import { type Comment, formatDate, type RatingCard } from '@/lib/ratings';

const props = defineProps<{
  rating: RatingCard;
  comments: Comment[];
}>();

const page = usePage();
const movieUrl = `/movies/${props.rating.movie.tmdb_id}`;
</script>

<template>
  <article class="mx-auto grid max-w-3xl gap-10 py-6">
    <header class="flex gap-6">
      <Link :href="movieUrl" class="w-24 shrink-0 sm:w-32">
        <MoviePoster :path="rating.movie.poster_path" :title="rating.movie.title" size="w342" />
      </Link>
      <div class="grid content-start gap-3">
        <Link :href="movieUrl" class="font-heading text-4xl tracking-tight hover:underline">
          {{ rating.movie.title }}
        </Link>
        <div class="flex flex-wrap items-center gap-x-3 gap-y-1 text-sm">
          <Link :href="`/u/${rating.username}`" class="font-medium hover:underline">{{ rating.username }}</Link>
          <StarScore :score="rating.score" />
          <time :datetime="rating.created_at" class="text-muted-foreground">{{ formatDate(rating.created_at) }}</time>
        </div>
      </div>
    </header>

    <div v-if="rating.review" class="grid gap-4">
      <SpoilerReview v-if="rating.has_spoilers" :review="rating.review" />
      <p v-else class="leading-relaxed whitespace-pre-line">{{ rating.review }}</p>
      <div class="flex items-center gap-4">
        <LikeButton :rating-id="rating.id" :count="rating.likes_count" :liked="rating.liked" />
        <Link
          v-if="page.props.auth.user?.is_admin"
          :href="`/ratings/${rating.id}`"
          method="delete"
          as="button"
          class="text-sm text-destructive underline-offset-4 hover:underline"
        >
          Delete review
        </Link>
      </div>
    </div>

    <MovieSection v-if="rating.review" :title="`Comments (${comments.length})`">
      <ul v-if="comments.length" class="mt-2 grid gap-6">
        <CommentItem v-for="comment in comments" :key="comment.id" :comment="comment" />
      </ul>
      <p v-else class="text-muted-foreground">No comments yet.</p>

      <div class="mt-6">
        <CommentForm
          v-if="page.props.auth.user"
          :action="`/ratings/${rating.id}/comments`"
          method="post"
          submit-label="Add comment"
        />
        <p v-else class="text-sm text-muted-foreground">
          <Link href="/login" class="text-foreground underline-offset-4 hover:underline">Log in</Link> to comment.
        </p>
      </div>
    </MovieSection>
  </article>
</template>
