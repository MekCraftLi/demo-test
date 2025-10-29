// src/utils/colorHash.ts
export function hashStringToHue(str: string): number {
    let hash = 0
    for (let i = 0; i < str.length; i++) {
        hash = str.charCodeAt(i) + ((hash << 5) - hash)
    }
    return Math.abs(hash % 360)
}

/** 获取背景色 */
export function getColorFromString(str: string): string {
    const hue = hashStringToHue(str)
    return `hsl(${hue}, 45%, 60%)` // 背景色
}

// /** 根据 HSL 背景色返回明显的文字/图标颜色 */
// export function getContrastColorFromString(str: string): string {
//     const hue = hashStringToHue(str)
//     const lightness = 60 // 与背景色相同
//     // 如果亮度 > 50%，前景色用深色，否则用浅色
//     return lightness > 50 ? '#111' : '#fff'
// }
