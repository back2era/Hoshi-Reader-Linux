<script lang="ts">
  let { snowfall = true }: { snowfall?: boolean } = $props();

  const flakes = [
    { left: "6%", size: 3, duration: "15s", delay: "-3s", drift: "16px", opacity: 0.35 },
    { left: "13%", size: 2, duration: "19s", delay: "-11s", drift: "-14px", opacity: 0.28 },
    { left: "21%", size: 4, duration: "14s", delay: "-6s", drift: "22px", opacity: 0.32 },
    { left: "29%", size: 2.5, duration: "21s", delay: "-15s", drift: "-18px", opacity: 0.25 },
    { left: "37%", size: 3, duration: "16s", delay: "-2s", drift: "12px", opacity: 0.3 },
    { left: "46%", size: 2, duration: "20s", delay: "-9s", drift: "-12px", opacity: 0.24 },
    { left: "54%", size: 3.5, duration: "17s", delay: "-13s", drift: "20px", opacity: 0.34 },
    { left: "63%", size: 2, duration: "18s", delay: "-5s", drift: "-16px", opacity: 0.28 },
    { left: "72%", size: 3, duration: "15s", delay: "-10s", drift: "14px", opacity: 0.32 },
    { left: "81%", size: 4, duration: "22s", delay: "-17s", drift: "-20px", opacity: 0.26 },
    { left: "89%", size: 2.5, duration: "16s", delay: "-7s", drift: "16px", opacity: 0.32 },
    { left: "95%", size: 3, duration: "19s", delay: "-14s", drift: "-14px", opacity: 0.26 },
  ];
</script>

<div class="pointer-events-none fixed inset-0 z-10 overflow-hidden" aria-hidden="true">
  <!-- Subtle midnight starlight aura -->
  <div
    class="absolute inset-x-0 top-0 h-56"
    style="background: radial-gradient(ellipse 70% 100% at 72% 0%, rgba(232, 201, 122, 0.08), transparent 70%), radial-gradient(ellipse 55% 85% at 24% 0%, rgba(142, 168, 217, 0.08), transparent 70%);"
  ></div>

  <!-- Minimalist Japanese starlight & bell garland along top edge -->
  <svg
    viewBox="0 0 1200 72"
    preserveAspectRatio="xMidYMin slice"
    class="absolute inset-x-0 top-0 h-14 w-full opacity-65"
    fill="none"
  >
    <!-- Delicate draped garland lines -->
    <path
      d="M-20 4 Q 180 34 380 8 T 790 12 T 1220 4"
      stroke="#e8c97a"
      stroke-opacity="0.32"
      stroke-width="0.9"
    />
    <path
      d="M120 0 Q 320 28 540 6 T 980 14 T 1240 2"
      stroke="#8ea8d9"
      stroke-opacity="0.22"
      stroke-width="0.7"
    />

    <!-- Tiny hanging threads & geometric anime stars -->
    <line x1="168" y1="18" x2="168" y2="34" stroke="#e8c97a" stroke-opacity="0.4" stroke-width="0.8" />
    <path
      d="M168 34 L170 40 L176 42 L170 44 L168 50 L166 44 L160 42 L166 40 Z"
      stroke="#e8c97a"
      stroke-opacity="0.7"
      stroke-width="0.9"
      fill="#e8c97a"
      fill-opacity="0.14"
    />

    <!-- Minimalist bell on left-center -->
    <line x1="342" y1="10" x2="342" y2="23" stroke="#e8c97a" stroke-opacity="0.4" stroke-width="0.8" />
    <path
      d="M336 33 C336 27 338.5 24 342 24 C345.5 24 348 27 348 33 L350 36 L334 36 Z"
      stroke="#e8c97a"
      stroke-opacity="0.6"
      stroke-width="0.9"
    />
    <circle cx="342" cy="37.5" r="1.2" fill="#e8c97a" fill-opacity="0.65" />

    <!-- Right-side 6-point star & tiny crimson ribbon sparkle -->
    <line x1="876" y1="12" x2="876" y2="28" stroke="#e8c97a" stroke-opacity="0.42" stroke-width="0.8" />
    <path
      d="M876 28 L878.5 34 L885 36.5 L878.5 39 L876 45 L873.5 39 L867 36.5 L873.5 34 Z"
      stroke="#e8c97a"
      stroke-opacity="0.78"
      stroke-width="0.9"
      fill="#e8c97a"
      fill-opacity="0.16"
    />
    <circle cx="876" cy="28" r="1.3" fill="#c85a66" fill-opacity="0.75" />

    <!-- Second minimalist bell on right -->
    <line x1="1044" y1="11" x2="1044" y2="26" stroke="#e8c97a" stroke-opacity="0.4" stroke-width="0.8" />
    <path
      d="M1037.5 36.5 C1037.5 30 1040 27 1044 27 C1048 27 1050.5 30 1050.5 36.5 L1052.5 39.5 L1035.5 39.5 Z"
      stroke="#e8c97a"
      stroke-opacity="0.62"
      stroke-width="0.9"
    />
    <circle cx="1044" cy="41" r="1.2" fill="#e8c97a" fill-opacity="0.65" />

    <!-- Constellation micro-stars -->
    <circle cx="248" cy="24" r="1.2" fill="#e8c97a" class="starlight-twinkle" style="--twinkle-duration:4s;--twinkle-delay:-1s" />
    <circle cx="520" cy="14" r="1.1" fill="#e6edf8" class="starlight-twinkle" style="--twinkle-duration:5s;--twinkle-delay:-2.5s" />
    <circle cx="688" cy="18" r="1.3" fill="#e8c97a" class="starlight-twinkle" style="--twinkle-duration:4.2s;--twinkle-delay:-0.5s" />
    <circle cx="962" cy="19" r="1.1" fill="#e6edf8" class="starlight-twinkle" style="--twinkle-duration:5.5s;--twinkle-delay:-3s" />
    <circle cx="1126" cy="22" r="1.3" fill="#e8c97a" class="starlight-twinkle" style="--twinkle-duration:4.8s;--twinkle-delay:-1.7s" />
  </svg>

  <!-- Gentle ambient snowfall -->
  {#if snowfall}
    {#each flakes as flake, i (i)}
      <span
        class="starlight-flake absolute -top-4 rounded-full bg-[#e6edf8]"
        style="left:{flake.left};width:{flake.size}px;height:{flake.size}px;--flake-duration:{flake.duration};--flake-delay:{flake.delay};--flake-drift:{flake.drift};--flake-opacity:{flake.opacity};box-shadow:0 0 6px rgba(232,201,122,0.22);"
      ></span>
    {/each}
  {/if}
</div>
