// Aether i18n — English / Vietnamese localization and phenomenon explanations.
import { UI_STRINGS } from "./i18n_ui.js";
import { SIM_TRANSLATIONS_1 } from "./i18n_sims_1.js";
import { SIM_TRANSLATIONS_2 } from "./i18n_sims_2.js";
import { SIM_TRANSLATIONS_3 } from "./i18n_sims_3.js";
import { SIM_TRANSLATIONS_4 } from "./i18n_sims_4.js";
import { SIM_TRANSLATIONS_5 } from "./i18n_sims_5.js";
import { SIM_TRANSLATIONS_6 } from "./i18n_sims_6.js";
export { UI_STRINGS };

const LANG_KEY = "aether-lang";
export const LANGS = ["vi", "en"];

const SLIME_MOLD_I18N = {
  name_vi: "Nấm nhầy Physarum polycephalum",
  category_vi: "Sinh học",
  desc_vi:
    "Thể plasmodium của nấm nhầy Physarum polycephalum: đàn tác nhân hóa hướng động tạo mạng mạch có củng cố đường mòn, mạng dòng chảy thích nghi Tero–Nakagaki tự giải mê cung, dòng chảy con thoi do co bóp nhu động, và trí nhớ quen hóa/dự đoán.",
  explain_vi:
    "Nấm nhầy Physarum polycephalum là một tế bào khổng lồ đa nhân không có hệ thần kinh, sống trong tự nhiên như một mạng mạch nguyên sinh chất (plasmodium) săn mồi bằng cách lan rộng rồi siết lại thành mạng lưới tối ưu nối các nguồn thức ăn.\n\n• Chế độ Foraging Network tái hiện mô hình đa tác nhân của Jones (2010): mỗi hạt cảm nhận ba điểm trước mặt (trái, thẳng, phải), bẻ hướng về phía có nồng độ chất dẫn dụ cao hơn, rồi tiết thêm chất dẫn dụ — hiện tượng stigmergy. Chất dẫn dụ khuếch tán và phân rã, nên những nhánh ít được đi qua sẽ mờ dần (cắt tỉa) còn các tuyến trục được củng cố thành mạch dày: mạng lưới tự tổ chức xuất hiện từ các quy tắc cục bộ rất đơn giản.\n\n• Chế độ Maze Solver dùng mô hình mạng mạch thích nghi Tero–Nakagaki: dòng chảy tuân theo định luật Poiseuille Q = (D/L)Δp và bảo toàn Kirchhoff tại mỗi nút; độ dẫn D của mỗi mạch tăng theo |Q|^γ và teo đi theo μD. Vì đường ngắn dẫn dòng mạnh hơn, nó được củng cố theo phản hồi dương, còn đường vòng và ngõ cụt khô cạn rồi biến mất — nấm nhầy “giải” mê cung mà không cần não.\n\n• Chế độ Shuttle Streaming mô phỏng dòng chảy con thoi thật của Physarum: thành mạch co bóp nhịp nhàng nhờ actomyosin (chu kỳ thực tế ~90 giây, vận tốc tới ~1 mm/s), tạo nguồn áp lực đẩy nguyên sinh chất qua lại; các dao động pha liên kết với nhau (đồng bộ Kuramoto) và mạch nào chịu ứng suất cắt lớn sẽ giãn to ra theo thời gian.\n\n• Chế độ Memory & Habituation mô phỏng hai phát hiện nổi tiếng: quen hóa với rào cản vị đắng vô hại (nấm nhầy dần dám băng qua, rồi phục hồi độ nhạy khi bỏ rào cản) và dự đoán nhịp khô hạn định kỳ (sau vài chu kỳ, quần thể co phòng vệ đúng thời điểm kể cả khi kích thích bị bỏ qua).\n\nGợi ý quan sát: kéo chuột trái để thả thêm thức ăn, chuột phải để vẽ vùng muối/ánh sáng xua; thử giảm Trail Decay để mạng dày lên hoặc tăng để mạch mảnh đi; trong chế độ Maze hãy tăng Flow Nonlinearity γ lên ~2.0 để thấy mạng hội tụ nhanh về đường ngắn nhất; trong Shuttle Streaming quan sát Sync Order tiến gần 1 khi các mạch đồng bộ pha.",
  explain_en:
    "Physarum polycephalum is a giant multinucleate single cell with no nervous system that forages by building a tubular protoplasmic network and pruning it into an efficient transport web.\n\n• Foraging Network implements Jones's (2010) multi-agent model: agents sense three points ahead, steer toward the strongest chemoattractant trail, and deposit more trail — stigmergy. Diffusion and decay erode unused branches while reinforced trunks persist as veins.\n\n• Maze Solver implements the Tero–Nakagaki adaptive flow network: Poiseuille flow Q = (D/L)Δp with Kirchhoff conservation, and dD/dt = |Q|^γ − μD. Short paths carry more flux, are reinforced by positive feedback, and longer loops and dead ends atrophy, so the plasmodium solves the maze without a brain.\n\n• Shuttle Streaming models peristaltic actomyosin contractions (real period ~90 s, speeds up to ~1 mm/s) that generate pressure sources and phase-locked oscillators (Kuramoto coupling), with tube radii adapting to wall shear stress.\n\n• Memory & Habituation reproduces habituation to a harmless bitter barrier (with spontaneous recovery) and anticipation of periodic dry shocks after repeated cycles.\n\nTry left-dragging to add food and right-dragging to paint salt/light repellent; raise Flow Nonlinearity γ in Maze mode to speed up shortest-path convergence, and watch Sync Order approach 1 in Shuttle Streaming as the veins phase-lock.",
  controls_vi: {
    behavior_mode: "Chế độ hành vi",
    agents: "Số tác nhân",
    sensor_angle_deg: "Góc cảm biến",
    sensor_offset: "Khoảng cách cảm biến",
    turn_angle_deg: "Góc quay",
    decay: "Phân rã đường mòn",
    diffusion: "Khuếch tán đường mòn",
    flow_gamma: "Độ phi tuyến dòng chảy γ",
    mortality: "Tốc độ teo mạch μ",
    stimulus_period: "Chu kỳ kích thích",
    time_scale: "Tốc độ thời gian",
    seed: "Hạt giống ngẫu nhiên",
  },
  options_vi: {
    behavior_mode: {
      foraging: "Mạng kiếm ăn (Jones)",
      maze: "Giải mê cung (Tero)",
      streaming: "Dòng chảy con thoi",
      memory: "Trí nhớ & Quen hóa",
    },
  },
  presets_vi: {
    foraging_network: "Mạng kiếm ăn",
    chemotaxis: "Hóa hướng động & Né tránh",
    maze: "Đường ngắn nhất trong mê cung",
    shuttle: "Dòng chảy con thoi",
    habituation: "Quen hóa & Trí nhớ",
  },
};

export const SIM_TRANSLATIONS = Object.assign(
  {},
  SIM_TRANSLATIONS_1,
  SIM_TRANSLATIONS_2,
  SIM_TRANSLATIONS_3,
  SIM_TRANSLATIONS_4,
  SIM_TRANSLATIONS_5,
  SIM_TRANSLATIONS_6,
  { slime_mold: SLIME_MOLD_I18N }
);

let currentLang = "vi";

function readInitialLang() {
  try {
    const params = new URLSearchParams(location.search);
    const q = params.get("lang");
    if (q && LANGS.includes(q.toLowerCase())) return q.toLowerCase();
    const saved = localStorage.getItem(LANG_KEY);
    if (saved && LANGS.includes(saved.toLowerCase())) return saved.toLowerCase();
  } catch {}
  return "vi";
}

currentLang = readInitialLang();
try {
  document.documentElement.lang = currentLang;
} catch {}

export function getLang() {
  return currentLang;
}

export function setLang(lang, persist = true) {
  const next = LANGS.includes(String(lang || "").toLowerCase()) ? String(lang).toLowerCase() : "vi";
  currentLang = next;
  try {
    document.documentElement.lang = next;
    if (persist) localStorage.setItem(LANG_KEY, next);
  } catch {}
  return next;
}

export function toggleLang() {
  return setLang(currentLang === "vi" ? "en" : "vi");
}

export function t(key, vars) {
  const table = UI_STRINGS[currentLang] || {};
  const fallback = UI_STRINGS.en || {};
  let str = table[key] !== undefined ? table[key] : fallback[key];
  if (str === undefined) str = key;
  if (typeof str === "string" && vars) {
    for (const [k, v] of Object.entries(vars)) {
      str = str.split("{" + k + "}").join(String(v));
    }
  }
  return str;
}

export function tShortcut(action) {
  const table = UI_STRINGS[currentLang] || {};
  const fallback = UI_STRINGS.en || {};
  const map = table.shortcuts || {};
  const fb = fallback.shortcuts || {};
  return map[action] || fb[action] || action;
}

export function translateMetric(label, lang = currentLang) {
  const key = String(label);
  const table = UI_STRINGS[lang] || {};
  const fallback = UI_STRINGS.en || {};
  return (table.metrics && table.metrics[key]) || (fallback.metrics && fallback.metrics[key]) || key;
}

export function getSimTranslation(id) {
  return SIM_TRANSLATIONS[id] || {};
}

export function getSimText(meta, lang = currentLang) {
  const tr = getSimTranslation(meta.id);
  if (lang === "vi") {
    return {
      name: tr.name_vi || meta.name,
      category: tr.category_vi || meta.category,
      description: tr.desc_vi || meta.description || "",
      explanation: tr.explain_vi || tr.explain_en || "",
      controls: tr.controls_vi || {},
      options: tr.options_vi || {},
      presets: tr.presets_vi || {},
    };
  }
  return {
    name: meta.name,
    category: meta.category,
    description: meta.description || "",
    explanation: tr.explain_en || "",
    controls: {},
    options: {},
    presets: {},
  };
}

export function getSimSearchHaystack(meta) {
  const tr = getSimTranslation(meta.id);
  return [meta.name, meta.category, meta.id, tr.name_vi, tr.category_vi, tr.desc_vi]
    .filter(Boolean)
    .join(" ")
    .toLowerCase();
}

export function getTranslationCoverage(metaList) {
  const missing = [];
  for (const meta of metaList || []) {
    const tr = getSimTranslation(meta.id);
    if (!tr.name_vi || !tr.explain_vi || !tr.controls_vi || !tr.presets_vi) missing.push(meta.id);
  }
  return missing;
}
