<script setup lang="ts">

import {Icon} from "@iconify/vue"
import "@/assets/font/font.css"
import {ref} from "vue";
import {invoke} from "@tauri-apps/api/core";
import {useRouter} from "vue-router";

const router = useRouter();


interface MenuItem {
  id: number;
  icon: string;
  name: string;
  path: string;
  subItems?: MenuItem[];
}

const menuItems: MenuItem[] = [
  {id: 0, icon: "home", name: "主页", path: "Home"},
  {
    id: 1, icon: "message-text", name: "MEK通信", path: "MekComm", subItems: [
      {id: 2, icon: "folder-multiple", name: "Flash", path: "Explorer"},
      {id: 3, icon: "arrow-right-bold", name: "通信转发", path: "Forward"},
    ]
  },
  {id: 4, icon: "console", name: "XTerminal", path: "xterm"},
  {id: 5, icon: "console", name: "MEKTerminal", path: "terminal"},
]

const selectedIndex = ref(0);
const selectedSubIndex = ref(0);


function changeIndex(index: number) {
  selectedIndex.value = index;
  selectedSubIndex.value = 0;
  for (const eachItem of menuItems) {
    if (eachItem.id === selectedIndex.value) {
      router.replace('/Main/' + eachItem.path);
    }
  }

}

function changeSubIndex(index: number) {


  for (const eachItem of menuItems) {
    if (eachItem.id === selectedIndex.value) {
      if (index === selectedSubIndex.value) {
        selectedSubIndex.value = 0;

        router.replace('/Main/' + eachItem.path);


      } else {
        selectedSubIndex.value = index;
      }
      if (eachItem.subItems != undefined) {

        for (const subItem of eachItem.subItems) {
          if (subItem.id === selectedSubIndex.value) {

            router.replace({path: '/Main/' + eachItem.path + '/' + subItem.path});


          }
        }

      }
    }
  }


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
</script>

<template>
  <div class="wrap">
    <div class="nav">
      <div class="btn">
        <div class="btn-item" @click="closeHandle"></div>
        <div class="btn-item" @click="maximizeHandle"></div>
        <div class="btn-item" @click="minimizeHandle"></div>
      </div>

      <div class="icon">
        <div class="icon-img">
          <img src="@/assets/svg-img/mekanism.svg" alt="Logo">
        </div>
        <div class="icon-con">
          <h2>MEK is</h2>
          <p>MEK Embedded Kommand</p>
        </div>
      </div>


      <!--        菜单栏-->
      <div class="line"></div>
      <div class="title"><p>Menu</p></div>
      <div class="menu">
        <div class="item" v-for="eachItem in menuItems" :key="eachItem.id"
             :class="{active: eachItem.id === selectedIndex}" @click="changeIndex(eachItem.id)">
          <div v-if="eachItem.id === selectedIndex" class="fill-block"/>
          <div class="licon">
            <Icon class="iconfont" :icon="`mdi:${eachItem.icon}`"/>
          </div>
          <div class="con">{{ eachItem.name }}</div>
        </div>
      </div>

      <div class="line"></div>
      <div class="title"><p>Func</p></div>
      <div class="subfunction">
        <div class="subitem" v-for="eachItem in menuItems[selectedIndex]?.subItems || []" :key="eachItem.id"
             :class="{active: eachItem.id === selectedSubIndex}" @click="changeSubIndex(eachItem.id)">
          <div class="licon">
            <Icon class="iconfont" :icon="`mdi:${eachItem.icon}`"/>
          </div>
          <div class="con">{{ eachItem.name }}</div>
        </div>
      </div>

    </div>
  </div>
</template>

<style scoped>

* {
  margin: 0;
  padding: 0;
  box-sizing: border-box;
  color: rgba(255, 255, 255, 0.6);
}

.wrap {

  --expend-width: 200px;
  --active-color: #f5f5f5;

  .nav {
    width: 100px;
    height: 100%;
    background: rgba(51, 38, 11, 0.7);
    border-radius: 20px 0 0 20px;
    overflow: hidden;
    transition: 0.5s;
    pointer-events: auto;
    backdrop-filter: blur(10px);
  }

  .nav:hover {
    width: calc(var(--expend-width) + 50px);
  }

  .btn {
    width: 55px;
    height: 10px;
    display: flex;
    justify-content: space-around;
    margin-left: 25px;
    margin-top: 25px;
  }

  .btn-item {
    width: 10px;
    height: 10px;
    border-radius: 50%;
    transition: 0.2s;
    transform-origin: center;
  }

  .btn-item:hover {
    transform: scale(1.2);
  }

  .btn-item:nth-child(1) {
    background: #eb5a56;
  }

  .btn-item:nth-child(2) {
    background: #f8bc33;
  }

  .btn-item:nth-child(3) {
    background: #62cb44;
  }

  .icon {
    width: calc(var(--expend-width) + 20px);
    height: 60px;
    margin-left: 25px;
    margin-top: 20px;
    display: flex;
  }

  .icon-img {
    width: 60px;
    height: 60px;
    border-radius: 50%;
  }

  .icon-img img {
    width: 100%;
    height: 100%;
  }

  .icon-con {
    height: 60px;
    margin-left: 25px;

  }

  .icon-con p {
    padding-top: 5px;
    font-size: 10px;
    color: white;
  }

  .icon-con h2 {
    font-weight: bold;
    color: white;
  }

  .line {
    width: 60px;
    height: 1px;
    background: rgba(245, 253, 255, 0.5);
    margin: 20px 25px;
    transition: 0.5s;
  }

  .nav:hover .line {
    width: var(--expend-width);
  }

  .title {
    width: 60px;
    margin-left: 25px;
    margin-bottom: 20px;
  }

  .menu {
    width: var(--expend-width);
    margin-left: 25px;
  }

  .subfunction {
    width: var(--expend-width);
    margin-left: 25px;
  }

  .item, .subitem {
    display: flex;
    position: relative;
    transition: width 0.5s;
    border-radius: 5px;
  }

  .item.active {
    background: var(--active-color);
    border-top-left-radius: 50px;
    border-bottom-left-radius: 50px;
    transition: width 0.5s;

    .licon .iconfont {
      color: #676371;
    }

    .con {
      color: #676371;
    }

    .fill-block {
      background: var(--active-color);
      position: absolute;
      height: 50px;
      width: 50px;
      left: calc(var(--expend-width) - 10px);
      transition: 0.5s;
    }
  }

  .nav:hover .item.active::after {
    left: calc(var(--expend-width) - 5px);
  }

  .nav:hover .item.active::before {
    left: calc(var(--expend-width) - 5px);
  }

  .item.active::before {
    content: "";
    position: absolute;
    top: -30px;
    left: 45px;
    width: 30px;
    height: 30px;
    border-bottom-right-radius: 25px;
    box-shadow: 10px 10px 0 var(--active-color);
    opacity: 1;
    transition: left 0.5s;
  }

  .item.active::after {
    content: "";
    position: absolute;
    bottom: -30px;
    left: 45px;
    width: 30px;
    height: 30px;
    border-top-right-radius: 25px;
    box-shadow: 10px -10px 0 var(--active-color);
    transition: left 0.5s;
  }


  .licon {
    width: 60px;
    height: 50px;
    display: flex;
    justify-content: center;
    align-items: center;
    z-index: 10;

    .iconfont {
      color: white;
    }
  }

  .con {
    width: 0;
    height: 50px;
    display: flex;
    justify-content: center;
    align-items: center;
    transition: opacity 0.5s;
    overflow: hidden;
    position: relative;
    left: -20px;
    white-space: nowrap;
    opacity: 0;
    color: #e8e8e8;
    z-index: 1;
  }


  .item:hover:not(.active) {
    background: rgba(255, 255, 255, 0.1);
  }

  .subitem.active::before {
    content: "";
    position: absolute;
    width: 40px;
    height: 40px;
    top: 5px;
    left: 8px;
    border-radius: 7px;
    background: rgba(255, 255, 255, 0.3);
  }

  .subitem:hover {
    background: rgba(255, 255, 255, 0.1);
  }

  .nav:hover .con {
    width: 160px;
    display: flex;
    justify-content: center;
    align-items: center;
    opacity: 1;
  }

  .iconfont {
    font-size: 20px;
  }

  .light {
    width: 6px;
    height: 50px;
    background: #eb5a56;
    position: absolute;
    left: -25px;
    transition: 0.5s;
    border-bottom-right-radius: 4px;
    opacity: 0;
  }

  .item:hover .light {
    opacity: 1;
  }
}
</style>