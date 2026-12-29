<script setup lang="ts">
import { Link, usePage } from '@inertiajs/vue3';
import { computed, ref } from 'vue';
import CommentForm from '@/components/CommentForm.vue';
import { Button } from '@/components/ui/button';
import { type Comment, formatDate } from '@/lib/ratings';

const props = defineProps<{
  comment: Comment;
}>();

const page = usePage();
const editing = ref(false);
const isOwn = computed(() => page.props.auth.user?.username === props.comment.username);
const canDelete = computed(() => isOwn.value || page.props.auth.user?.is_admin);
const url = computed(() => `/comments/${props.comment.id}`);
</script>

<template>
  <li class="grid gap-2">
    <div class="flex flex-wrap items-center gap-x-3 text-sm">
      <Link :href="`/u/${comment.username}`" class="font-medium hover:underline">{{ comment.username }}</Link>
      <time :datetime="comment.created_at" class="text-muted-foreground">{{ formatDate(comment.created_at) }}</time>
      <span v-if="comment.updated_at !== comment.created_at" class="text-muted-foreground">(edited)</span>
    </div>

    <CommentForm
      v-if="editing"
      :action="url"
      method="put"
      :body="comment.body"
      submit-label="Save"
      @saved="editing = false"
      @cancel="editing = false"
    />
    <p v-else class="leading-relaxed whitespace-pre-line">{{ comment.body }}</p>

    <div v-if="canDelete && !editing" class="flex gap-3">
      <Button v-if="isOwn" variant="link" size="sm" class="h-auto p-0" @click="editing = true">Edit</Button>
      <Link
        :href="url"
        method="delete"
        as="button"
        preserve-scroll
        class="text-sm text-destructive underline-offset-4 hover:underline"
      >
        Delete
      </Link>
    </div>
  </li>
</template>
