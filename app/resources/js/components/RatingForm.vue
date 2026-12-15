<script setup lang="ts">
import { Form } from '@inertiajs/vue3';
import MovieSection from '@/components/MovieSection.vue';
import StarRatingInput from '@/components/StarRatingInput.vue';
import { Button } from '@/components/ui/button';
import { Label } from '@/components/ui/label';
import { Textarea } from '@/components/ui/textarea';
import type { Rating } from '@/lib/ratings';

const props = defineProps<{
  tmdbId: number;
  rating: Rating | null;
}>();

const action = `/movies/${props.tmdbId}/rating`;
</script>

<template>
  <MovieSection title="Your rating">
    <Form :action="action" method="put" class="grid gap-4" #default="{ errors, processing }">
      <fieldset class="grid gap-2" :aria-describedby="errors.score ? 'rating-score-error' : undefined">
        <legend class="mb-2 text-sm font-medium">Score</legend>
        <StarRatingInput name="score" :default-value="rating?.score" :invalid="!!errors.score" />
        <p v-if="errors.score" id="rating-score-error" class="text-sm text-destructive">{{ errors.score }}</p>
      </fieldset>

      <div class="grid gap-2">
        <Label for="rating-review">Review (optional)</Label>
        <Textarea
          id="rating-review"
          name="review"
          maxlength="5000"
          rows="5"
          :default-value="rating?.review ?? ''"
          :aria-invalid="errors.review ? true : undefined"
          :aria-describedby="errors.review ? 'rating-review-error' : undefined"
        />
        <p v-if="errors.review" id="rating-review-error" class="text-sm text-destructive">{{ errors.review }}</p>
      </div>

      <Button type="submit" class="justify-self-start" :disabled="processing">
        {{ rating ? 'Update rating' : 'Save rating' }}
      </Button>
    </Form>

    <Form v-if="rating" :action="action" method="delete" #default="{ processing }">
      <Button type="submit" variant="ghost" class="text-destructive" :disabled="processing">Delete rating</Button>
    </Form>
  </MovieSection>
</template>
