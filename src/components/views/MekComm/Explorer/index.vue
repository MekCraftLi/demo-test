<script setup lang="ts">

import {ref} from "vue";
import type {Component} from "vue";
import {HomeOutlined, LeftOutlined, ReloadOutlined, RightOutlined, UpOutlined, FileSearchOutlined, BarsOutlined, StarOutlined} from "@ant-design/icons-vue";
import Breadcrumb from "@/components/views/MekComm/Explorer/Breadcrumb.vue";
import FileArea from "@/components/views/MekComm/Explorer/FileArea.vue";
import {useFileSystem} from "@/stores/filesystem";
import TreeNode from "./TreeNode.vue"

interface ButtonItem {
  label: string; // 按钮名字
  callback: (() => void) | null;
  icon: Component;
}
const fs = useFileSystem();



function requestFiles(): void {
  fs.loadFloderFromBackEnd("/");
}
const breadcrumbRef = ref<Breadcrumb | null>(null);

function goParent() {
  fs.goParentFolder();
  breadcrumbRef.value?.deletePathNode();
}

function openFolder(foldername: FolderNode) {

  const path = fs.getNodePath(foldername);

  const pathArr = fs.buildPathArray(foldername);

  console.log("路径数组:", pathArr);

  console.log("当前文件夹路径：" + path);

  console.log("当前面包屑:", fs.breadcrumb);

  console.log("当前树状图:", fs.treeData);
  if(foldername.children !== undefined) {
    breadcrumbRef.value?.addPathNode(foldername.name);
  }


}


const buttons: ButtonItem[] = [
  {label: "返回", callback: goParent, icon: LeftOutlined},
  {label: "前进", callback: null, icon: RightOutlined},
  {label: "上一级", callback: goParent, icon: UpOutlined},
  {label: "刷新", callback: requestFiles, icon: ReloadOutlined},
  {label: "主页", callback: null, icon: HomeOutlined},
]

function handleSelect(node: FolderNode) :void {
  if (node.type === 'folder') {
    fs.enterFolderByPath(fs.getNodePath(node))
  } else {
    console.log("文件点击：", node);
  }
}

</script>

<template>
  <div class="wrap">
    <div class="titlebar">
      <div class="button-container">

        <div
            v-for="btn in buttons"
            :key="btn.label"
            class="toolbar-button"
            @click="btn.callback?.()"
        >
          <component :is="btn.icon" class="icon"></component>
        </div>

      </div>

      <div class="line"></div>

      <Breadcrumb class="breadcrumb" ref="breadcrumbRef"></Breadcrumb>


      <div class="line"></div>

      <div class="search-container">
        <input class="input" placeholder= "在 文件夹 中搜索"/>
        <file-search-outlined></file-search-outlined>
      </div>

    </div>


    <div class="left-bar-container">
      <div class="bar-title">
        <StarOutlined class="font-star"/>收藏夹
      </div>
      <div class="favorite-dirs">

      </div>

      <div class="sidebar-line"/>

      <div class="tree-title">

        <BarsOutlined class="font-tree"></BarsOutlined>
        树状图
      </div>

      <div class="tree-view-box">
        <TreeNode v-for="node in fs.treeData" :key="node.key" :node="node" @select="handleSelect"></TreeNode>
      </div>


    </div>


    <div class="body-container">
      <FileArea class="fileArea" @open-folder="openFolder"></FileArea>
    </div>

  </div>
</template>

<style scoped>

.wrap {
  display: grid;
  width: 100%;
  height: 100%;


  grid-template-columns: 200px 1fr;
  grid-template-rows: 60px auto 30px;


}

.titlebar {
  grid-column: 1 / 3;
  grid-row: 1;
  background-color: #ededed;
  margin-bottom: 5px;
  margin-right: 15px;
  margin-top: 15px;
  border-radius: 20px;
  display: flex;
  align-items: center;
}

.button-container {
  pointer-events: auto;
  display: flex;
  margin-left: 10px;
}

.toolbar-button {

  display: flex;
  align-items: center;
  gap: 5px;
  width: 30px;
  height: 30px;
  justify-content: center;
  margin: auto 5px auto auto;
  border-radius: 4px;
  transition: background-color 0.3s;
  background-color: transparent;
}

.toolbar-button:hover {
  background-color: #ddd;
}

.icon {
  font-size: 16px;
}

.line {
  width: 1px;
  height: 25px;
  margin: 7.5px 20px 7.5px auto;
  background-color: #ccc;
}

.breadcrumb {
  width: 700px;
  margin-right: 20px;
}


.search-container {
  display: flex;

  margin-right: 20px;
}
.input {
  width: 200px;
  height: 20px;
  background-color: #fff;
  padding: 0 0 0 7px;
  border-radius: 5px;
  margin-right: 10px;
}

.left-bar-container {
  grid-column: 1;
  grid-row: 2;
  background-color: #fff;
  border-radius: 20px 0 0 20px;
  border-right: 1px solid #ccc;
  display: flex;
  flex-direction: column;

  align-items: center;


  .bar-title {

    margin: 5px 20px 5px 20px;
    height: 32px;
    display: flex;
    width: 80%;
    align-items: center;
    justify-content: center;
    background-color: #e6dac8;
    border-radius: 10px;
    color: #575757;
    .font-star {
      margin-right: 3px;
    }
  }

  .tree-title {
    margin: 5px 20px 5px 20px;
    height: 32px;
    display: flex;
    width: 80%;
    align-items: center;
    justify-content: center;
    background-color: #d68d9a;
    border-radius: 10px;
    color: #575757;


    .font-tree {
      margin-right: 3px;
    }

  }

  .favorite-dirs {
    height: 100px;
    width: 100%;
  }
}

.tree-view-box {
  width: 200px;
  margin-left: 50px;
  left: 0;
  overflow: auto;
}

.sidebar-line {
  width: 80%;
  height: 2px;
  background-color: #ccc;

}

.body-container {
  grid-column: 2;
  grid-row: 2;
  background-color: #fff;
  margin: 0 15px 0 0;
  border-radius: 0 20px 20px 0;
}

</style>