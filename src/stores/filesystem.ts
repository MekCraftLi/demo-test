import {defineStore} from 'pinia';
import {ref, computed} from 'vue';
import {invoke} from "@tauri-apps/api/core";

// ---------- 数据结构 ----------
export interface BaseNode {
    id: string;
    name: string;
    parent?: FolderNode | null;

}

export interface FolderNode extends BaseNode {
    type: 'folder';
    children: FileNode[];
}

export interface FileLeaf extends BaseNode {
    type: 'file';
    size?: number;
    extension?: string;
}

export type FileNode = FolderNode | FileLeaf;


// ---------- 工具函数 ----------



/**
 * @brief 按照路径查找节点
 * @param root
 * @param path
 */
function findNodeByPath(root: FileNode, path: string): FileNode | null {

    console.log("filesystem.ts:49, path:" + path);
    if (path === "/") return root;

    const parts = path.split("/").filter(Boolean);

    let cur: FileNode = root;

    for (const p of parts) {
        if (cur.type !== "folder") return null;

        const next = cur.children.find(c => c.name === p);
        if (!next) return null;

        cur = next;
    }

    return cur;
}


/**
 * @brief 创建子项目
 * @param parent
 * @param child
 */
function addChild(parent: FolderNode, child: FileNode) {
    child.parent = parent;
    parent.children.push(child);
}


/**
 * @brief 获取路径数组
 * @param node
 */
function buildPathArray(node: FileNode) {
    const arr: FileNode[] = [];
    let cur: FileNode | null = node;
    while (cur) {
        arr.unshift(cur);
        cur = cur.parent ?? null;
    }
    return arr;
}


/**
 * @brief 构建扁平树
 * @param node
 */
function buildTreeView(node: FileNode) {
    const tree = {
        key: node.id,
        label: node.name,
        type: node.type,
        children: [] as any[],
    };

    if (node.type === 'folder') {
        tree.children = node.children.map(buildTreeView);
    }

    return tree;
}


/**
 * @brief 根据路径进入目录
 * @param root
 * @param path
 * @param currentFolder
 */
function enterFolderWithPath(root: FolderNode, path: string, currentFolder: any) {
    const node = findNodeByPath(root, path);
    if (node && node.type === "folder") {
        currentFolder.value = node;
    }
}


/**
 * @brief 解析路径字符串
 * @param path
 */
function getPathArray(path: string) {
    if (path === "/") {
        return [{name: "Root", path: "/"}];
    }

    const parts = path.split("/").filter(Boolean);

    const arr = [{name: "Root", path: "/"}];
    let cur = "";

    for (const p of parts) {
        cur += "/" + p;
        arr.push({name: p, path: cur});
    }

    return arr;
}

// ---------- Pinia Store ----------
export const useFileSystem = defineStore('filesystem', () => {
    const root = ref<FolderNode>(createRoot());
    const currentFolder = ref<FolderNode>(root.value);
    const history: FileNode[] = ref([]);
    let historyIndex = ref(-1);

    /* 后端请求文件夹 */
    async function loadFloderFromBackEnd(path: string) {

        console.log("Loading backend path:", path);

        const files = await invoke<any[]>("list_resources", {path});

        console.log(files);
    }

    /**
     * @brief 创建根目录
     */
    function createRoot(): FolderNode {

        loadFloderFromBackEnd("/")
        return {
            id: 'root',
            name: 'Root',
            type: 'folder',
            children: [],
            parent: null,
        };
    }



    function recordHistory(node: FileNode) {
        if (historyIndex.value < history.value.length - 1) {
            history.value = history.value.slice(0, historyIndex.value + 1);
        }

        history.value.push(node);

        historyIndex.value++;
    }


    function enterFolderByPath(path: string) {
        console.log("filesystem.ts:176, path:" + path);
        const node = findNodeByPath(root.value, path);
        if (node && node.type === "folder") {
            currentFolder.value = node;
            recordHistory(node);
        }
    }

    function historyGoBack() {
        if (historyIndex.value > 0) {
            historyIndex.value--;
            currentFolder.value = history.value[historyIndex.value] as FolderNode;
        }
    }

    function historyGoForward() {
        if (historyIndex.value < history.value.length - 1) {
            historyIndex.value++;
            currentFolder.value = history.value[historyIndex.value] as FolderNode;
        }
    }


    function enterFolder(folder: FolderNode) {
        if (folder && folder.type === "folder") {
            currentFolder.value = folder;
            recordHistory(folder);
        }
    }

    function goParentFolder() {
        if (currentFolder.value.parent) {
            currentFolder.value = currentFolder.value.parent;
            recordHistory(node);
        }
    }


    /**
     * @brief 根据parent链生成绝对路径
     * @param node
     */
    function getNodePath(node: FileNode): string {
        const parts: string[] = [];
        let cur: FileNode | null = node;
        while (cur) {
            parts.unshift(cur.name);
            cur = cur.parent ?? null;
        }
        const ret = "/" + parts.slice(1).join("/");

        console.log(ret);

        return ret;
    }

    const currentPath = computed(() => getNodePath(currentFolder.value));

    const breadcrumb = computed(() => getPathArray(currentPath.value));

    const treeData = computed(() => [buildTreeView(root.value)]);


// ---------- 第一层：系统目录 ----------
    const folderUsers: FolderNode = {
        id: "users",
        name: "Users",
        type: "folder",
        parent: root.value,
        children: []
    };

    const folderSystem: FolderNode = {
        id: "system",
        name: "System",
        type: "folder",
        parent: root.value,
        children: []
    };

    const folderTemp: FolderNode = {
        id: "temp",
        name: "Temp",
        type: "folder",
        parent: root.value,
        children: []
    };

    root.value.children.push(folderUsers, folderSystem, folderTemp);

// ---------- 第二层：Users 下 ----------
    const folderAlice: FolderNode = {
        id: "alice",
        name: "Alice",
        type: "folder",
        parent: folderUsers,
        children: []
    };

    const folderBob: FolderNode = {
        id: "bob",
        name: "Bob",
        type: "folder",
        parent: folderUsers,
        children: []
    };

    folderUsers.children.push(folderAlice, folderBob);

// ---------- Alice 目录 ----------
    const folderAliceDocs: FolderNode = {
        id: "alice-docs",
        name: "Documents",
        type: "folder",
        parent: folderAlice,
        children: []
    };

    const folderAlicePics: FolderNode = {
        id: "alice-pics",
        name: "Pictures",
        type: "folder",
        parent: folderAlice,
        children: []
    };

    const aliceNote: FileLeaf = {
        id: "alice-note",
        name: "notes.txt",
        type: "file",
        size: 2048,
        extension: "txt",
        parent: folderAlice
    };

    folderAlice.children.push(folderAliceDocs, folderAlicePics, aliceNote);

// ---------- Alice/Documents 下 ----------
    folderAliceDocs.children.push(
        {
            id: "alice-doc1",
            name: "thesis.docx",
            type: "file",
            extension: "docx",
            size: 5500000,
            parent: folderAliceDocs
        },
        {
            id: "alice-doc2",
            name: "cv.pdf",
            type: "file",
            extension: "pdf",
            size: 420000,
            parent: folderAliceDocs
        }
    );

// ---------- Alice/Pictures 下 ----------
    const folderAliceHoliday: FolderNode = {
        id: "alice-holiday",
        name: "Holiday",
        type: "folder",
        parent: folderAlicePics,
        children: []
    };

    folderAlicePics.children.push(
        folderAliceHoliday,
        {
            id: "alice-pic1",
            name: "selfie.png",
            type: "file",
            size: 350000,
            extension: "png",
            parent: folderAlicePics
        }
    );

// ---------- Alice/Pictures/Holiday 下 ----------
    folderAliceHoliday.children.push(
        {
            id: "holiday-pic1",
            name: "beach.jpg",
            type: "file",
            size: 800000,
            extension: "jpg",
            parent: folderAliceHoliday
        },
        {
            id: "holiday-pic2",
            name: "mountain.jpg",
            type: "file",
            size: 900000,
            extension: "jpg",
            parent: folderAliceHoliday
        }
    );

// ---------- Bob 下 ----------
    folderBob.children.push(
        {
            id: "bob-todo",
            name: "todo.txt",
            type: "file",
            size: 300,
            extension: "txt",
            parent: folderBob
        },
        {
            id: "bob-music",
            name: "music.mp3",
            type: "file",
            size: 3400000,
            extension: "mp3",
            parent: folderBob
        }
    );

// ---------- System 下 ----------
    const folderDrivers: FolderNode = {
        id: "drivers",
        name: "Drivers",
        type: "folder",
        parent: folderSystem,
        children: []
    };

    const folderLogs: FolderNode = {
        id: "logs",
        name: "Logs",
        type: "folder",
        parent: folderSystem,
        children: []
    };

    folderSystem.children.push(folderDrivers, folderLogs);

// ---------- Drivers 下 ----------
    folderDrivers.children.push(
        {
            id: "drv1",
            name: "usb.sys",
            type: "file",
            extension: "sys",
            size: 55000,
            parent: folderDrivers
        },
        {
            id: "drv2",
            name: "audio.sys",
            type: "file",
            extension: "sys",
            size: 72000,
            parent: folderDrivers
        }
    );

// ---------- Logs 下 ----------
    folderLogs.children.push(
        {
            id: "syslog1",
            name: "2025-01-01.log",
            type: "file",
            extension: "log",
            size: 12000,
            parent: folderLogs
        },
        {
            id: "syslog2",
            name: "2025-01-02.log",
            type: "file",
            extension: "log",
            size: 15000,
            parent: folderLogs
        }
    );

// ---------- Temp 下 ----------
    folderTemp.children.push(
        {
            id: "temp1",
            name: "cache_001.tmp",
            type: "file",
            extension: "tmp",
            size: 20000,
            parent: folderTemp
        },
        {
            id: "temp2",
            name: "cache_002.tmp",
            type: "file",
            extension: "tmp",
            size: 18000,
            parent: folderTemp
        }
    );

    return {
        root,
        currentFolder,
        currentPath,
        breadcrumb,
        treeData,
        addChild,
        enterFolder,
        goParentFolder,
        buildPathArray,
        getNodePath,
        enterFolderWithPath,
        historyGoBack,
        historyGoForward,
        loadFloderFromBackEnd
    };
});
