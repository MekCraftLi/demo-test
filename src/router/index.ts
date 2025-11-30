import {createRouter, createWebHistory} from 'vue-router'

import Splash from '@/windows/Splash.vue'
import Main from '@/windows/Main.vue'

import SerialTran from '@/components/SerialTran.vue'
import Explorer from "@/components/views/ExplorerView/index.vue"
import Retrans from "@/components/Retrans.vue";
import MekShell from "@/components/views/ShellView/MekShell.vue"
import XTerm from "@/components/views/ShellView/XTerm.vue"


import MekComm from "@/components/views/MekComm/index.vue"
import MekCommExplorer from "@/components/views/MekComm/Explorer/index.vue"


import Home from "@/components/views/Home/Index.vue"
import Files from "@/components/views/ExplorerView/Files.vue"


const index = createRouter({
    history: createWebHistory(),

    routes: [
        {
            path: '/',
            component: Splash,
        },
        {
            path: '/main',
            component: Main,
            children: [
                {
                    path: 'home',
                    component: Home,
                },
                {
                    path: 'serial',
                    component: SerialTran
                },
                {
                    path: 'explorer',
                    component: Explorer,
                    children: [
                        {
                            path: 'Home',
                            component: Files,
                        },
                        {
                            path: 'Files',
                            component: Files,
                        }
                    ]
                },
                {
                    path: 'retrans',
                    component: Retrans
                },
                {
                    path: 'terminal',
                    component: MekShell
                },
                {
                    path: 'xterm',
                    component: XTerm
                },
                {
                    path: 'MekComm',
                    component: MekComm,
                    children: [
                        {
                            path: 'Explorer',
                            component: MekCommExplorer,
                        },
                        {
                            path: "Forward",
                            component: Retrans
                        }
                    ]
                }
            ]
        }
    ]
})

export default index;