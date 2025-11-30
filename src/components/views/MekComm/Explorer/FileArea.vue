<script setup lang="ts">
import { FolderNode, useFileSystem} from "@/stores/filesystem"
import {computed, onMounted} from "vue";
import {emit} from "@tauri-apps/api/event";

const fs = useFileSystem();

const folder = computed(() => fs.currentFolder);

const emit = defineEmits(['open-folder', 'open-file'])

// 打开文件夹
function open(f: FolderNode) {
  emit("open-folder", f);
  fs.enterFolder(f)
}

onMounted(() => {
  console.log(fs.root.children)
})





</script>

<template>
<div class="wrap">
  <div
    v-for="f in folder.children"
    :key="f.id"
    class="file-item"
    @dblclick="open(f)"
  >
  <div class="icon">
    <span v-if="f.type === 'folder'">📁</span>
    <span v-else>📄</span>
  </div>
    <div class="name">{{ f.name }}</div>
  </div>
</div>
</template>

<style scoped>

.wrap {
  display: flex;
  flex-wrap: wrap;
  gap: 12px;
  padding: 10px;
}

.file-item {
  width: 100px;
  text-align: center;
  cursor: pointer;
}

.icon {
  font-size: 32px;
}
</style>