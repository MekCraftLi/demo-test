export interface BaseNode {
    id: string;
    name: string;
    type: 'file' | 'folder'
    parent: FolderNode | null;
}

export interface FolderNode extends BaseNode {
    type: 'folder';
    children: FileNode[];
}

export interface FileLeaf extends BaseNode {
    type: 'file';
    size: number;
    extension: string | null;
}

export type FileNode = FolderNode | FileLeaf;


/**
 * @brief 构建Root节点
 */
export function createRoot(): FolderNode {
    return {
        id: 'root',
        name: '/',
        type: 'folder',
        children: [],
        parent: null,
    };
}


/**
 * @brief 添加子节点
 * @param parent 父节点
 * @param child 子节点
 */
export function addChild(parent: FolderNode, child: FileNode) {
    child.parent = parent;
    parent.children.push(child);
}


/**
 * @brief 进入文件夹
 * @param node
 */
export function enterFolder(node: FileNode): FolderNode | null {
    if (node.type !== 'folder') {
        return null;
    }

    return node; // 直接返回当前文件夹对象作为新的currentFolder
}


/**
 * @brief 返回父目录
 * @param current
 */
export function goParent(current: FolderNode): FolderNode {
    return current.parent ?? current; //没有parent 停在 root
}

/**
 * @brief 构建目录树
 * @param node
 */
export function buildTreeView(node: FileNode) {
    const tree = {
        label: node.name,
        key: node.id,
        type: node.type,
        children: [] as any[]
    };

    if (node.type === 'folder') {
        tree.children = node.children.map(buildTreeView);
    }

    return tree;
}


/**
 * @brief 构建路径栏数组
 * @param node
 */
export function buildPathArray(node: FileNode) {
    const arr: FileNode[] = [];
    let cur: FileNode | null = node;

    while (cur) {
        arr.unshift(cur);// 前面插入
        cur = cur.parent ?? null;
    }

    return arr;
}