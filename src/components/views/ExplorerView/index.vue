<script setup lang="ts">

import Breadcrumb from "./Breadcrumb.vue";
import {onMounted, ref} from "vue";


const breadcrumb = ref(null);

function handlePathChange(newPath: string) {
  console.log('子路由发来的路径:', newPath);
  breadcrumb.value.addPathNode(newPath);
}

function handlePathBack() {
  breadcrumb.value.deletePathNode();
}


onMounted(() => {
  breadcrumb.value.clearPathNode();
})



</script>

<template>
  <div class="root">

    <!--    路径栏-->
    <Breadcrumb class="breadcrumb" ref="breadcrumb"/>

    <RouterView v-slot="{Component}">
      <component :is="Component" @gotoFiles="handlePathChange" @goback="handlePathBack"/>
    </RouterView>



  </div>
</template>

<style scoped>

.breadcrumb {
  position: absolute;
  width: 60%;
  left: 31%;
  top: 40px;

}

</style>