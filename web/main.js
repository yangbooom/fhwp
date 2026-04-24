import { invoke } from '@tauri-apps/api/core';
import { open, save } from '@tauri-apps/plugin-dialog';

let docId = null;
let pageCount = 1;
let currentPage = 1;

const $ = (id) => document.getElementById(id);
const status = (msg) => ($('status').textContent = msg);

async function renderPage() {
  if (!docId) return;
  const svg = await invoke('render_page_svg', { doc_id: docId, page_num: currentPage - 1 });
  $('svgContainer').innerHTML = svg;
  $('pageNum').value = currentPage;
}

$('openBtn').onclick = async () => {
  const path = await open({ filters: [{ name: 'HWP', extensions: ['hwp', 'hwpx'] }] });
  if (!path || Array.isArray(path)) return;
  const result = await invoke('open_document', { path });
  docId = result.docId;
  pageCount = result.pageCount;
  currentPage = 1;
  $('docInfo').textContent = JSON.stringify(result, null, 2);
  status(`열림: ${path}`);
  await renderPage();
};

$('prevPageBtn').onclick = async () => {
  currentPage = Math.max(1, currentPage - 1);
  await renderPage();
};

$('nextPageBtn').onclick = async () => {
  currentPage = Math.min(pageCount, currentPage + 1);
  await renderPage();
};

$('pageNum').onchange = async (e) => {
  const n = Number(e.target.value || 1);
  currentPage = Math.min(pageCount, Math.max(1, n));
  await renderPage();
};

$('insertBtn').onclick = async () => {
  if (!docId) return;
  await invoke('insert_text', {
    doc_id: docId,
    section_idx: Number($('sectionIdx').value),
    paragraph_idx: Number($('paragraphIdx').value),
    char_offset: Number($('charOffset').value),
    text: $('insertText').value,
  });
  status('텍스트 삽입 완료');
  await renderPage();
};

$('saveHwpBtn').onclick = async () => {
  if (!docId) return;
  const path = await save({ defaultPath: 'document.hwp' });
  if (!path) return;
  await invoke('save_document_hwp', { doc_id: docId, path });
  status(`HWP 저장 완료: ${path}`);
};

$('saveHwpxBtn').onclick = async () => {
  if (!docId) return;
  const path = await save({ defaultPath: 'document.hwpx' });
  if (!path) return;
  await invoke('save_document_hwpx', { doc_id: docId, path });
  status(`HWPX 저장 완료: ${path}`);
};

$('exportSvgBtn').onclick = async () => {
  if (!docId) return;
  const path = await save({ defaultPath: 'svgs', directory: true });
  if (!path) return;
  const files = await invoke('export_all_pages_svg', { doc_id: docId, out_dir: path });
  status(`SVG ${files.length}개 저장: ${path}`);
};
