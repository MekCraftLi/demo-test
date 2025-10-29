<script setup lang="ts">

import {ref, computed, onMounted} from 'vue';
import {invoke} from "@tauri-apps/api/core";


// 文件节点
interface FileNode {
  name: string;           // 文件名
  type: "File";           // 类型：文件
  size: number;           // 文件大小（字节）
}

// 目录节点（可包含子节点）
interface DirectoryNode {
  name: string;                   // 目录名
  type: "Directory";              // 类型：目录
  items: Array<FileNode | DirectoryNode>; // 子文件/目录
}

// 根节点类型
type FileSystemNode = FileNode | DirectoryNode;


const fsData = ref<FileSystemNode | null>({});

// type: "directory",
// name: "/",
// items: [
//   {
//     type: "directory",
//     name: "config",
//     items: [
//       {type: "File", name: "system.json", size: 2048},
//       {type: "File", name: "user.json", size: 1024},
//       {
//         type: "directory",
//         name: "profiles",
//         items: [
//           {type: "File", name: "admin.json", size: 512},
//           {type: "File", name: "guest.json", size: 256}
//         ]
//       }
//     ]
//   },
//   {type: "File", name: "readme.txt", size: 512},
//   {
//     type: "directory",
//     name: "logs",
//     items: [
//       {type: "File", name: "boot.log", size: 10240},
//       {type: "File", name: "error.log", size: 2048},
//       {type: "File", name: "network.log", size: 4096}
//     ]
//   },
//   {
//     type: "directory",
//     name: "assets",
//     items: [
//       {
//         type: "directory",
//         name: "images",
//         items: [
//           {type: "File", name: "logo.png", size: 10240},
//           {type: "File", name: "background.jpg", size: 204800}
//         ]
//       },
//       {
//         type: "directory",
//         name: "icons",
//         items: [
//           {type: "File", name: "icon1.svg", size: 5120},
//           {type: "File", name: "icon2.svg", size: 6144},
//           {type: "File", name: "icon3.svg", size: 8192}
//         ]
//       }
//     ]
//   },
//   {
//     type: "directory",
//     name: "docs",
//     items: [
//       {type: "File", name: "manual.pdf", size: 1024000},
//       {type: "File", name: "changelog.txt", size: 1024}
//     ]
//   }
// ]


// 当前目录
const currentDir = ref<DirectoryNode>(fsData.value as DirectoryNode);
// 访问历史栈
const pathStack = ref<DirectoryNode[]>([]);
// 选中节点
const selectedFile = ref<FileSystemNode | null>(null);
// 文件内容
const fileContent = ref('');
// 是否处于编辑状态
const isEditing = ref(false);

// 当前目录下的文件/文件夹
const currentItems = computed(() => currentDir.value.items);


const emit = defineEmits<{
  (e: 'gotoFiles', pahtNode: string): void;
  (e: 'goback'): void
}>();


function enterFolder(node: FileSystemNode) {
  if (node.type === 'Directory') {
    console.log("进入文件夹：",node.name);
    pathStack.value.push(currentDir.value);
    currentDir.value = node as DirectoryNode;
    selectedFile.value = null;
    isEditing.value = false;
    emit("gotoFiles", node.name);
  }
}

function goBack() {
  if (pathStack.value.length > 0) {
    currentDir.value = pathStack.value.pop() as DirectoryNode;
    selectedFile.value = null;
    isEditing.value = false;
    emit("goback");
  }
}

function getFullPath(node: FileSystemNode): string {

  let filepath: string = "/";

  for (const eachPath of pathStack.value ){
    filepath += eachPath.name + '/'
  }
  filepath += currentDir.value.name + '/' + node.name;

  return filepath;
}

// 单击选中
function selectNode(node: FileSystemNode) {
  selectedFile.value = node;
  isEditing.value = false;

  if (node.type === 'File') {
    // 读取文件内容
    readFile(node);
  }
}

// 读取文件
async function readFile(node: FileNode) {


  fileContent.value = await invoke<string>('read_file', { path: getFullPath(node) });
  console.log("文件读取内容：",fileContent.value);
}

// 编辑文件
function editFile() {
  if (selectedFile.value && selectedFile.value.type === 'File') {
    isEditing.value = true;
  }
}

// 保存文件
async function saveFile() {
  if (selectedFile.value && selectedFile.value.type === 'File') {
    await invoke('write_file', {
      path: getFullPath(selectedFile.value),
      content: fileContent.value
    });

    console.log("保存文件", selectedFile.value.name, fileContent.value);
    isEditing.value = false;
  }
}

// 取消编辑
function cancelEdit() {
  isEditing.value = false;
}

// 删除文件/文件夹
async function deleteFile() {
  if (!selectedFile.value) return;

  if (confirm(`确定删除 ${selectedFile.value.name} ?`)) {
    await invoke('delete_file', { path: getFullPath(selectedFile.value) });

    console.log("删除文件/文件夹")
    currentDir.value.items = currentDir.value.items.filter(f => f !== selectedFile.value);
    selectedFile.value = null;
    fileContent.value = '';
    isEditing.value = false;
  }
}

// 新建文件
async function newFile() {
  const name = prompt('输入新文件名');
  if (!name) return;


  console.log("新建文件", name);
  const newNode: FileNode = {name, type: 'File', size: 0};
  await invoke('create_file', { path: getFullPath(newNode) });
  currentDir.value.items.push(newNode);
}

async function newFolder() {
  console.log("新建文件夹")
  const name = prompt("输入新文件夹名称");
  if (!name) return;

  const newNode: DirectoryNode = {name, type: "Directory", items:[]};
  //await invoke('create_folder', {path: getFullPath(newNode)});
  currentDir.value.items.push(newNode);
}


// 重命名文件/文件夹
async function renameFile() {
  if (!selectedFile.value) return;
  const newName = prompt('输入新名称', selectedFile.value.name);
  if (!newName) return;

  //await invoke('rename_file', { oldPath: selectedFile.value.name, newPath: newName });
  console.log("重命名文件", selectedFile.value.name, newName);
  selectedFile.value.name = newName;
}

onMounted( async () => {
  console.log("开始调用rust后端的文件系统")
  fsData.value = await invoke<DirectoryNode>('get_filesystem');
  currentDir.value = fsData.value;
  console.log(JSON.stringify(fsData.value, null, 2));
})
</script>

<template>
  <div class="root">
    <div class="File-explorer-container">
      <!-- 左侧：文件夹和文件列表 -->
      <div class="File-list-panel">
        <button @click="goBack" :disabled="pathStack.length === 0">🔙 返回上一级</button>

        <div class="items">
          <div
              v-for="(node, idx) in currentItems"
              :key="node.name + idx"
              class="item"
              :class="{ selected: selectedFile === node }"
              @click="selectNode(node)"
              @dblclick="enterFolder(node)"
          >
            <span v-if="node.type === 'Directory'">📁</span>
            <span v-else>📄</span>
            {{ node.name }}
          </div>
        </div>
      </div>

      <!-- 右侧：操作按钮 + 文件预览/编辑 -->
      <div class="operations-panel">
        <div class="buttons">
          <button @click="newFile">新建</button>
          <button @click="deleteFile" :disabled="!selectedFile">删除</button>
          <button @click="renameFile" :disabled="!selectedFile">重命名</button>
          <button @click="editFile" :disabled="!selectedFile || selectedFile.type !== 'File'">编辑</button>
          <button @click="newFolder" >新建文件夹</button>
        </div>

        <!-- 文件预览 -->
        <div v-if="selectedFile && selectedFile.type === 'File' && !isEditing" class="preview">
          <h4>预览: {{ selectedFile.name }}</h4>
          <pre>{{ fileContent }}</pre>
        </div>

        <!-- 文件编辑 -->
        <div v-if="isEditing" class="editor">
          <h4>编辑: {{ selectedFile?.name }}</h4>
          <textarea v-model="fileContent" rows="15" cols="50"></textarea>
          <div class="editor-actions">
            <button @click="saveFile">保存</button>
            <button @click="cancelEdit">取消</button>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>

<style scoped>

.root {
  position: absolute;
  width: 95%;
  height: 85%;
  top: 55%;
  left: 50%;
  transform: translate(-50%, -50%);

  background: rgba(199, 185, 202, 0.15);
  backdrop-filter: blur(5px);
  border-radius: 14px;
  border: 1px solid rgba(255, 255, 255, 0.3);
  box-shadow: 3px 3px 8px rgba(0, 0, 0, 0.3);
  z-index: 0;
}

.File-explorer-container {
  display: flex;
  gap: 16px;
  height: 100%;
}

.File-list-panel {
  width: 250px;
  border: 1px solid #ccc;
  padding: 8px;
  display: flex;
  flex-direction: column;
}

.items {
  margin-top: 8px;
  overflow-y: auto;
  flex: 1;
}

.item {
  cursor: pointer;
  padding: 4px;
}

.item.selected {
  background-color: #d0eaff;
}

.operations-panel {
  flex: 1;
  display: flex;
  flex-direction: column;
  padding: 8px;
}

.buttons {
  margin-bottom: 8px;
  display: flex;
  gap: 8px;
}

.preview, .editor {
  border: 1px solid #ccc;
  padding: 8px;
  flex: 1;
  overflow-y: auto;
}

.editor-actions {
  margin-top: 8px;
  display: flex;
  gap: 8px;
}
</style>