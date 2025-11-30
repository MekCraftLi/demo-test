<template>
  <li>
    <div class="node-label" @click="onClick">

      <span v-if="node.type === 'folder'">

        <CaretDownOutlined v-if="isOpen"></CaretDownOutlined>
        <CaretRightOutlined v-else></CaretRightOutlined>

        {{ isOpen ? '📂' : '📁' }}
      </span>
      <span v-else>📄</span>
      {{ node.label }}
    </div>

    <ul v-show="isOpen" v-if="node.children?.length">
      <TreeNode v-for="child in node.children" :key="child.key" :node="child" @select="onSelect"/>
    </ul>
  </li>
</template>

<script setup lang="ts">
import {ref} from 'vue'
import type {PropType} from 'vue'
import {DownOutlined, RightOutlined, CaretRightOutlined, CaretDownOutlined} from '@ant-design/icons-vue'

const props = defineProps<{
  node: any
}>();

const emit = defineEmits<{
  (e: 'select', node: any): void
}>()

const isOpen = ref(false)

function onClick() {
  if (props.node.type === 'folder') {
    isOpen.value = !isOpen.value
  }
  emit('select', props.node)
}

function onSelect(node: any) {
  emit('select', node)
}
</script>

<style scoped>
ul {
  list-style: none;
  padding-left: 20px;
}

.node-label {
  cursor: pointer;
  user-select: none;
}
</style>
