<script setup lang="ts">
import { Form } from '@inertiajs/vue3';
import { ref } from 'vue';
import StarRatingInput from '@/components/StarRatingInput.vue';
import { Button } from '@/components/ui/button';
import { Checkbox } from '@/components/ui/checkbox';
import { Label } from '@/components/ui/label';
import { Textarea } from '@/components/ui/textarea';
import type { Rating } from '@/lib/ratings';

const props = defineProps<{
  tmdbId: number;
  rating: Rating | null;
}>();

const action = `/movies/${props.tmdbId}/rating`;
const score = ref(props.rating?.score ?? 0);
</script>

<template>
  <div class="grid gap-4">
    <Form :action="action" method="put" class="grid gap-4" #default="{ errors, processing }">
      <fieldset class="grid gap-2" :aria-describedby="errors.score ? 'rating-score-error' : undefined">
        <legend class="mb-2 text-xs tracking-widest text-muted-foreground uppercase">Your rating</legend>
        <StarRatingInput v-model="score" name="score" :invalid="!!errors.score" />
        <p v-if="errors.score" id="rating-score-error" class="text-sm text-destructive">{{ errors.score }}</p>
      </fieldset>

      <template v-if="score">
        <div class="grid gap-2">
          <Label for="rating-review">Review (optional)</Label>
          <Textarea
            id="rating-review"
            name="review"
            maxlength="5000"
            rows="4"
            :default-value="rating?.review ?? ''"
            :aria-invalid="errors.review ? true : undefined"
            :aria-describedby="errors.review ? 'rating-review-error' : undefined"
          />
          <p v-if="errors.review" id="rating-review-error" class="text-sm text-destructive">{{ errors.review }}</p>
        </div>

        <div class="flex items-center gap-2">
          <Checkbox id="rating-has-spoilers" name="has_spoilers" :default-value="rating?.has_spoilers ?? false" />
          <Label for="rating-has-spoilers">Contains spoilers</Label>
        </div>

        <Button type="submit" class="justify-self-start" :disabled="processing">
          {{ rating ? 'Update rating' : 'Save rating' }}
        </Button>
      </template>
    </Form>

    <Form v-if="rating" :action="action" method="delete" #default="{ processing }">
      <Button type="submit" variant="ghost" class="text-destructive" :disabled="processing">Delete rating</Button>
    </Form>
  </div>
</template>
