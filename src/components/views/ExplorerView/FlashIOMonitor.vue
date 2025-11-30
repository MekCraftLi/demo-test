<script setup lang="ts">

interface ResourceItem {
  name: string;
  path: string;
  type: string;
  size: number;
  modified?: number;
}

import {invoke} from "@tauri-apps/api/core";

function folderList() {
  let ret = invoke<ResourceItem[]>("list_resources", {path: "/"});
  console.log(ret);
}

</script>

<template>
<div class="root">

  <div class="write">
    <button class="ls" @click="folderList"></button>
  </div>
</div>
</template>

<style scoped>

.write {
  height: 40%;
  width: 90%;
  background: #999;
}

.ls {
  height: 30px;
  width: 30px;
  background: #7695FF;
}

</style>