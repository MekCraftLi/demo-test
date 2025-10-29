<script setup lang="ts">
import {ref, nextTick, onMounted, type Ref, onBeforeUnmount, watch} from 'vue'
import {DynamicScroller} from 'vue-virtual-scroller'
import {Home, User} from "lucide-vue-next"
import {getColorFromString} from "@/lib/utils/colorHase.ts"
import {listenOutputs, sendInput, startSession, stopSession} from "@/lib/utils/shell.ts";
import {UnlistenFn} from "@tauri-apps/api/event";
import {invoke} from "@tauri-apps/api/core";
import {useRouter} from "vue-router";

interface TerminalLine {
  id: number
  kind: 'prompt' | 'output'
  text: string
  editable?: boolean
  path?: string[]
}

const scrollerRef = ref<InstanceType<typeof DynamicScroller> | null>(null)
const activeEditable = ref<HTMLElement | null>(null)

const lines = ref<TerminalLine[]>([])
const currentPath = ref<string[]>(['home', 'user'])
const history = ref<string[]>([])
let historyIndex = -1
let idCounter = 0

let unlisten: UnlistenFn | null = null;
const sid = 'main';

const router = useRouter();


function addPrompt(prefill = ''): void {
  const item: TerminalLine = {
    id: idCounter++,
    kind: 'prompt',
    text: prefill,
    path: [...currentPath.value],
    editable: true
  }
  // setAllPromptsLocked()
  lines.value.push(item)
  nextTick(() => {
    scrollToBottom()
  })
}

function setAllPromptsLocked(): void {
  for (const it of lines.value) {
    if (it.kind === 'prompt') {
      it.editable = false
    }
  }
}

function addOutput(text: string | number): void {
  const lastIndex = lines.value.length - 1
  const lastLine = lines.value[lastIndex]

  const outputItem = {
    id: idCounter++,
    kind: 'output',
    text: String(text)
  }

  if (lastLine && lastLine.kind === 'prompt') {
    // 插入在最后一个输入行之前
    lines.value.splice(lastIndex, 0, outputItem)
  } else {
    // 万一没有输入行，直接追加
    lines.value.push(outputItem)
  }
  nextTick(() => {

      scrollToBottom()
      placeCaretAtEnd(activeEditable.value)

  });

}

function submitCurrentPrompt(): void {
  const el = activeEditable.value
  if (!el) return
  const finalText = el.innerText.trim()

  const current = lines.value[lines.value.length - 1]
  current.text = finalText
  current.editable = false

  if (finalText) history.value.push(finalText)
  historyIndex = history.value.length

  // 发送到后端
  simulateExecution(finalText);

  // **立即添加新输入行**
  addPrompt('')


}

function simulateExecution(cmd: string, pathSnapshot: string[]): void {
  const parts = cmd.split(/\s+/)
  const base = parts[0].toLowerCase()

  switch (base) {
    case 'exit':
      lines.value = [];
      idCounter = 0;
      stopSession(sid);
      addPrompt('')
      router.replace("/Main")
      return;


    default:
      sendInput(sid, cmd);

  }
}

function onKeyDown(ev: KeyboardEvent, item: TerminalLine, index: number): void {
  if (ev.key === 'Enter') {
    ev.preventDefault()
    submitCurrentPrompt()
  } else if (ev.key === 'ArrowUp') {
    ev.preventDefault()
    if (history.value.length === 0) return
    if (historyIndex > 0) historyIndex--
    setEditableText(history.value[historyIndex] ?? '')
  } else if (ev.key === 'ArrowDown') {
    ev.preventDefault()
    if (history.value.length === 0) return
    if (historyIndex < history.value.length - 1) historyIndex++
    setEditableText(history.value[historyIndex] ?? '')
  } else if ((ev.ctrlKey || ev.metaKey) && ev.key.toLowerCase() === 'c') {
    ev.preventDefault()
    addOutput('^C')
    setEditableText('')
  }
}

function setEditableText(text: string): void {
  const last = lines.value[lines.value.length - 1]
  if (!last || last.kind !== 'prompt') return

  last.text = text
  nextTick(() => {
    if (activeEditable.value) {
      activeEditable.value.innerText = text
      placeCaretAtEnd(activeEditable.value)
    }
  })
}


function isEditablePrompt(index: number): boolean {
  const item = lines.value[index]

  let ret =  !!(item && item.kind === 'prompt' && item.editable === true && index === lines.value.length - 1)

  return ret
}

function scrollToBottom(): void {
  nextTick(() => {
    try {
      scrollerRef.value?.scrollToItem(lines.value.length - 1)
    } catch {
    }
  })
}

function placeCaretAtEnd(el: HTMLElement | null): void {
  if (!el) return
  el.focus()
  const range = document.createRange()
  range.selectNodeContents(el)
  range.collapse(false)
  const sel = window.getSelection()
  if (!sel) return
  sel.removeAllRanges()
  sel.addRange(range)
}

function onPaste(e: ClipboardEvent): void {
  e.preventDefault()
  const text = e.clipboardData?.getData('text') ?? ''
  document.execCommand('insertText', false, text)
}

function escapeHtml(str: string): string {
  return str
      .replaceAll('&', '&amp;')
      .replaceAll('<', '&lt;')
      .replaceAll('>', '&gt;')
      .replaceAll('\n', '<br/>')
}

function formatPath(pathArr: string[]): string {
  return pathArr.join('/')
}

function getColor(segment: string): string {
  return getColorFromString(segment)
}

async function maximizeHandle() {
  await invoke('maximize_window', {
    label: 'MEKs-Embedded-Kommand',
  });
}

async function minimizeHandle() {
  await invoke('minimize_window', {
    label: 'MEKs-Embedded-Kommand',
  });
}

async function closeHandle() {
  await invoke('close_window', {
    label: 'MEKs-Embedded-Kommand',
  });
}


watch(
    () => activeEditable.value,
    async (newVal) => {
      if (newVal) {
        await nextTick(() => {
          activeEditable.value?.focus();
          const el = document.querySelector('.prompt-input') as HTMLElement | null
          if (el) {
            el.focus();
            console.log("watch中执行聚焦")
            document.addEventListener('focusout', resistBlurByAccident);

          } else {
            console.log("watch未找到prompt-input")
          }
        })

      } else {
        document.addEventListener('focusout', resistBlurByAccident);
      }
    },
    {deep: true}
)

async function resistBlurByAccident(e) {
  console.log("失焦元素",e.target)
  await nextTick(() => {
    activeEditable.value?.focus();
    const el = document.querySelector('.prompt-input') as HTMLElement | null
    if (el) {

      document.removeEventListener('focusout', resistBlurByAccident);
      console.log("去除失焦监听")
      el.focus();
      console.log("回调中执行聚焦")
      placeCaretAtEnd(activeEditable.value)
    } else {
      console.log("回调未找到prompt-input")
    }
  })
}

onMounted(async () => {
  addPrompt('')
  /* 启动shell会话 */
  document.addEventListener('focusin', (e) => {
    console.log('获得焦点的元素:', e.target);
  });

  document.addEventListener('focusout', resistBlurByAccident);
  await startSession(sid);

  unlisten = await listenOutputs((e) => {
    // e = { session_id, stream, payload }
    const text = e.payload; // 单条输出
    addOutput(text);

    nextTick(() => {
// 给 DynamicScroller 一点时间渲染
      requestAnimationFrame(() => {
        scrollToBottom()
        placeCaretAtEnd(activeEditable.value)
      })
    });
  });
})

onBeforeUnmount(async () => {
  if (unlisten) {
    await unlisten();
  }
});
</script>


<template>
  <div class="root" style="z-index: 6;">
    <div class="titlebar">
      <div class="buttons">
        <div class="button" @click="minimizeHandle" style="background:#58bf58"/>
        <div class="button" @click="maximizeHandle" style="background: #bdbd56"/>
        <div class="button" @click="closeHandle" style="background: #ba3838"/>
      </div>
    </div>
    <div class="background"/>
    <svg id="mekanism-logo" viewBox="0 0 523.96 464.71">
      <path
          d="m254.29,49.71c-29.58,0-54.34-20.55-60.83-48.15-28.63,7.12-55.43,18.86-79.56,34.41,6.86,10.03,10.88,22.17,10.88,35.24,0,8.94-1.89,17.44-5.28,25.13,42.66-.91,84.11-3.13,108.3-7.87,47.06-9.22,89.73-42.16,97.23-86.16-3.17-.83-6.36-1.6-9.57-2.31-5.9,28.38-31.05,49.71-61.18,49.71Z"
          fill="#555"
          fill-opacity="0.5"
      />
      <path
          d="m474.79,257.21c0-29.07,19.85-53.5,46.74-60.49-7.2-28.2-18.91-54.6-34.31-78.39-9.56,5.94-20.84,9.38-32.93,9.38-14.93,0-28.63-5.24-39.38-13.98l-17.23,61.53c17.11,25.41,27.11,56.01,27.11,88.95,0,18.16-3.04,35.6-8.63,51.86,10.52,1.4,23.08,5.68,26.41,17.89,3.4,12.46,4.23,38.07,4.31,57.94,5.23-1.42,10.73-2.19,16.41-2.19,10.85,0,21.05,2.77,29.94,7.63,14.21-24.17,24.72-50.79,30.73-79.07-28.11-6.11-49.17-31.12-49.17-61.06Z"
          fill="#333"
          fill-opacity="0.5"
      />
      <path
          d="m357.79,318.71l-62.57-67.57c-9.2,26.7-34.89,56.12-34.89,56.12l-85.7-66.3-1.85,5.76,83.42,79.45-48.42,138.55,150-146Z"
          fill="#555"
          fill-opacity="0.5"
      />
      <path
          d="m212.94,111.62l-39.54,123.33,85.46,66.12s24.9-28.51,34.45-54.87l-12.18-13.15,50.86-112.67c25.04,12.33,46.37,31.04,61.89,54l17.2-61.44c-14.01-11.46-22.95-28.88-22.95-48.39,0-11.28,3-21.85,8.23-30.99-21.28-12.71-44.49-22.54-69.08-28.93-7.17,44.35-50.03,77.59-97.34,86.86-24.21,4.74-65.7,6.96-108.39,7.87-9.83,21.64-31.61,36.7-56.92,36.7-12.26,0-23.68-3.54-33.33-9.64-14.48,24.38-25.19,51.27-31.29,79.87,28.59,5.74,50.13,30.99,50.13,61.27s-20.32,54.06-47.68,60.72c7.02,27.38,18.29,53.06,33.06,76.29,9.61-6.02,20.95-9.51,33.12-9.51,17.24,0,32.85,6.98,44.15,18.27l36.53-36.53c-29.13-28.9-47.18-68.96-47.18-113.24,0-71.11,46.54-131.34,110.81-151.92Z"
          fill="#555"
          fill-opacity="0.3"
      />
      <path
          d="m439.76,336.55c-3.32-12.16-15.8-16.46-26.3-17.87-7.39,21.19-19.14,40.35-34.16,56.4l36.12,36.12c7.7-8.13,17.55-14.19,28.65-17.28-.1-19.79-.94-45.03-4.31-57.38Z"
          fill="#555"
          fill-opacity="0.5"
      />
    </svg>
    <div class="table-box">
      <div class="terminal-wrap">
        <DynamicScroller
            ref="scrollerRef"
            class="output-area"
            :items="lines"
            :min-item-size="40"
            key-field="id"
        >
          <template #default="{ item, index }">
            <div :class="['line', item.type]">
              <!-- 提示符行（包括可编辑的最后一行） -->
              <template v-if="item.kind === 'prompt'">
                <div class="prompt-prefix">
                  <template v-for="(segment, index) in item.path" :key="index">

                    <!-- 路径段内容渲染 -->
                    <span
                        class="path-segment"
                        :class="{'is-last': index === item.path.length - 1}"
                        :style="{ '--random-background-color': getColor(segment) }"
                    >

                        <!-- 根目录图标 -->
                        <template v-if="segment === '/'">
                          <Home/>  <!-- 可换成根目录图标 -->
                        </template>

                      <!-- Home 图标 -->
                        <template v-else-if="segment === 'home'">
                          <Home height="100%"/> {{ segment }}
                        </template>

                      <!-- Home 图标 -->
                        <template v-else-if="segment === 'user'">
                          <User height="100%"/> {{ segment }}
                        </template>

                      <!-- 一般路径 -->
                        <template v-else>
                          {{ segment }}
                        </template>

                      <!-- 箭头，不渲染最后一个 -->
                        <span
                            class="arrow"
                            v-if="index !== item.path.length - 1"
                            :style="`border-left: 12px solid var(--random-background-color)`"
                        ></span>

                      </span>
                  </template>
                </div>


                <!-- 如果是最后一项并且是可编辑态，使用 contenteditable -->
                <span
                    v-if="isEditablePrompt(index)"
                    class="prompt-input"
                    contenteditable="true"
                    ref="activeEditable"
                    @keydown="onKeyDown($event, item, index)"
                >{{ item.text }}</span>

                <!-- 历史 prompt（锁定） -->
                <span v-else class="prompt-locked">{{ item.text }}</span>
              </template>

              <!-- 输出行（不显示路径） -->
              <template v-else>
                <div class="output-text" v-html="escapeHtml(item.text)"></div>
              </template>
            </div>
          </template>
        </DynamicScroller>
      </div>
    </div>
  </div>
</template>

<style scoped>
.root {
  position: relative;
  width: 100%;
  height: 100%;
  overflow: hidden;
}


.background {
  position: absolute;
  width: 100%;
  height: 100%;
  background-image: linear-gradient(to right top, rgb(31, 6, 51) 0, rgb(13, 7, 50) 30%, rgb(8, 26, 50) 70%, rgb(8, 51, 32));
}

#mekanism-logo {
  position: absolute;
  width: 80%;
  top: 10%;
  right: -20%;
  opacity: 0.8;
}

.titlebar {
  position: absolute;
  width: 100%;
  height: 25px;
  background-image: linear-gradient(to right, rgba(120, 77, 255, 0.47), rgba(239, 77, 255, 0.44));
  z-index: 2;
}

.buttons {
  position: absolute;
  height: 80%;
  width: 100px;
  right: 10px;
  top: 10%;
  border-radius: 15px;
  display: flex;
  align-items: center; /* 垂直居中 */
  justify-content: space-around;
}

.button {
  width: 17px;
  height: 17px;
  border-radius: 50%;
  box-shadow: 2px 1px 2px #03346E;
}

.button:hover {
  scale: 1.1;
}


.terminal-wrap {
  position: absolute;
  height: calc(100% - 25px);
  width: 100%;
  bottom: 0;
  left: 0;
  display: flex;
  flex-direction: column;
  color: #e6eef8;
  font-family: ui-monospace, SFMono-Regular, Menlo, Monaco, "Roboto Mono", "Noto Mono", monospace;
  padding: 12px;
  box-sizing: border-box;
  overflow: hidden;

  user-select: text; /* 允许选中 */
  -webkit-user-select: text;
  -moz-user-select: text;
  -ms-user-select: text;
}

/* 虚拟滚动区 */
.output-area {
  flex: 1;
  overflow-y: auto;
  padding-right: 6px;

}

/* 每一行 */
.line {

  @font-face {
    font-family: "MapleMonoNFCNThin";
    src: url("@/assets/font/MapleMono-NF-CN-Thin.ttf") format("ttf");
    font-weight: normal;
    font-style: normal;
  }

  font-family: "Maple Mono NF CN", system-ui;

  padding: 2px 6px;
  display: flex;
  align-items: center;
  gap: 0;
  white-space: pre-wrap;
  word-break: break-word;


}

/* 提示符前缀（显示路径） */
.prompt-prefix {
  display: flex;
}

/* 最后一个色块有圆角 */
.path-segment {

  /* 存储背景色的变量 */
  --random-background-color: #000;

  background-color: var(--random-background-color);

  /* 内边距 */
  padding: 2px 2px 2px 12px;

  /* 内部元素副轴对齐 */
  align-items: center;

  position: relative;


  /* 箭头覆盖右侧 */
  margin-right: 0;

  white-space: nowrap;

  display: inline-flex;


}

/* 最后一个路径色块圆角 */
.path-segment.is-last {
  border-radius: 0 14px 14px 0;
  padding: 2px 8px 2px 8px;
}

/* 箭头三角形 */
.path-segment .arrow {
  width: 0;
  height: 0;
  border-top: 14px solid transparent;
  border-bottom: 14px solid transparent;
  position: absolute;
  right: -12px;
  top: 0;
  z-index: 1;
}

/* 可编辑输入 */
.prompt-input {
  outline: none;
  caret-color: #ffcd00;
  white-space: pre-wrap;
  min-height: 18px;
  display: inline-block;
  flex: 1 1 auto;
}

/* placeholder 风格（通过 data-placeholder 属性模拟）
.prompt-input:empty::before {
  content: attr(data-placeholder);
  color: #6b6f76;
}
*/

/* 锁定的历史命令文本 */
.prompt-locked {
  color: #cfe3ff;
  flex: 1 1 auto;
}

/* 输出行样式 */
.output-text {
  color: #d7d7d7;
  /*padding-left: calc((5ch)); /* 给提示符留白 */
  flex: 1 1 auto;
  height: 40px;
}

/* 小屏或窄宽处理 */
@media (max-width: 600px) {
  .prompt-prefix {
    font-size: 12px;
  }

  .prompt-input {
    font-size: 14px;
  }
}
</style>