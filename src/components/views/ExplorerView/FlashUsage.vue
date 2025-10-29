<script setup lang="ts">
import {ref, onMounted, watch, onUnmounted} from 'vue';

const canvas = ref<HTMLCanvasElement | null>(null);

// props
const size = 250;       // 圆直径
const percent = ref(0.6); // 占比 0~1，可动态绑定

// 动画控制
let animationId: number;
let t = 0;

// 绘制函数
function drawLiquid() {
  if (!canvas.value) return;
  const ctx = canvas.value.getContext('2d');
  if (!ctx) return;

  const width = canvas.value.width;
  const height = canvas.value.height;
  const radius = width / 2;
  const A = 12; // 波幅
  const k = 2 * Math.PI / width; // 波长
  const H = height * (1 - percent.value); // 水位高度

  ctx.clearRect(0, 0, width, height);

  const gradient = ctx.createRadialGradient(radius + 60, radius - 50, 10, radius, radius, radius);
  gradient.addColorStop(0, 'rgb(166,176,218)'); // 高光
  gradient.addColorStop(0.7, '#7f81da');             // 主色
  gradient.addColorStop(1, '#7586d1');               // 暗面

// 2️⃣ 填充圆形
  ctx.beginPath();
  ctx.arc(radius, radius, radius * 0.8, 0, Math.PI * 2);
  ctx.fillStyle = gradient;
  ctx.fill();


  // 圆形裁剪
  ctx.save();
  ctx.beginPath();
  ctx.arc(radius, radius, radius * 0.8, 0, 2 * Math.PI);
  ctx.clip();


  // 绘制波形
  ctx.beginPath();
  for (let x = 0; x <= width; x++) {
    const y = A * Math.sin(k * x + t) + H;
    if (x === 0) ctx.moveTo(x, y);
    else ctx.lineTo(x, y);
  }
  ctx.lineTo(width, height);
  ctx.lineTo(0, height);
  ctx.closePath();

  // 填充颜色或渐变
  const grad = ctx.createLinearGradient(0, H, 0, height);
  grad.addColorStop(0, 'rgba(23,250,255,0.36)');
  grad.addColorStop(0.2, 'rgba(105,251,255,0.36)');
  grad.addColorStop(1, 'rgba(25,4,158,0.85)');
  ctx.fillStyle = grad;
  ctx.fill();
  ctx.restore(); // 恢复到使用clip之前的状态

  ctx.save();
  ctx.beginPath();
  ctx.arc(radius, radius, radius, 0, 2 * Math.PI);
  ctx.clip();

  ctx.beginPath();
  ctx.arc(radius, radius, radius, 0, 2 * Math.PI * percent.value);
  ctx.strokeStyle = "#39bed5";
  ctx.lineWidth = 45;
  ctx.lineCap = "round";
  ctx.stroke();

}

// 动画循环
function animate() {
  t += 0.05; // 波动速度
  drawLiquid();
  animationId = requestAnimationFrame(animate);
}

onMounted(() => {
  animate();
});

onUnmounted(() => {
  cancelAnimationFrame(animationId);
});

function hovertest() {
  console.log('hovertest');
}
</script>

<template>

  <div class="background" :style="`min-width: ${size + 100}px`">
    <div class="decorate"></div>
    <div class="info">
      <span class="info-text">
        Flash空间占用
      </span>
    </div>
    <div class="water-ball-container" :style="`width: ${size}px; height: ${size}px;`">
      <canvas ref="canvas" :width="size" :height="size"></canvas>
      <div class="percentage">{{ Math.round(percent * 100) }}%</div>
    </div>
    <div class="clip"/>

  </div>

</template>

<style scoped>


.background {
  position: absolute;
  margin: 8px;
  background-image: linear-gradient(to right, rgb(60, 142, 172), rgb(54, 109, 151));
  width: calc(100% - 16px);
  height: calc(100% - 16px);
  border-radius: 24px;
  box-shadow: 4px 4px 4px 0 rgba(0, 0, 0, 0.2),
  0 6px 20px 0 rgba(0, 0, 0, 0.19);

}

.decorate {
  position: absolute;
  transform: translate(-50%, -50%);
  top: 50%;
  left: 50%;
  width: 100%;
  height: 80%;
  background: rgba(255, 255, 255, 0.3);
}

.water-ball-container {
  position: absolute;
  transform: translate(0, -50%);
  top: 50%;
  margin: 0 16px;
  border-radius: 50%;

  canvas {
    position: absolute;

    transform: translate(-50%, -50%);
    top: 50%;
    left: 50%;
    display: block;

  }
}

.info {
  position: absolute;
  transform: translate(0, -50%);
  top: 50%;
  right: 16px;
  height: 100px;
  width: 60%;
  border-radius: 50px;
  background-image: linear-gradient(to left, rgba(161, 180, 255, 0.84), rgba(187, 161, 255, 0.84) 50%);
  transition: transform 0.1s ease;

  .info-text {
    position: absolute;
    right: 30px;
    font-size: 25px;
    top: 50%;
    transform: translate(0, -50%);
  }
}

.info:hover {
  transform: translate(1%, -49%);
  background-color: rgb(187, 161, 255);
}

.percentage {
  position: absolute;
  top: 50%;
  left: 50%;
  transform: translate(-50%, -50%);
  font-size: 50px;
  font-weight: bold;
  color: #ffffff;
  pointer-events: none;

}


</style>