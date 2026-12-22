import "./style.css";
import { open, save } from "@tauri-apps/plugin-dialog";

const invoke = window.__TAURI__.core.invoke;
const byId = (id) => document.getElementById(id);
const toast = byId("toast");
let selectedDirectory = null;
let activeShare = false;
let pendingDownload = null;
let toastTimer;
const isAndroid = /Android/i.test(navigator.userAgent);

function notify(message, kind = "success") {
  toast.textContent = message;
  toast.dataset.kind = kind;
  toast.classList.add("visible");
  clearTimeout(toastTimer);
  toastTimer = setTimeout(() => toast.classList.remove("visible"), 3600);
}

function setBusy(button, busy, label) {
  button.disabled = busy;
  button.classList.toggle("busy", busy);
  if (label) button.querySelector("span:first-child").textContent = label;
}

function errorMessage(error) {
  return typeof error === "string" ? error : error?.message ?? "The operation could not be completed.";
}

async function loadDefaultDirectory() {
  if (isAndroid) {
    selectedDirectory = "";
    byId("download-dir").textContent = "Choose a save location when receiving";
    byId("choose-folder").classList.add("hidden");
    return;
  }
  try {
    selectedDirectory = await invoke("default_download_directory");
    byId("download-dir").textContent = selectedDirectory.split(/[\\/]/).filter(Boolean).at(-1) || selectedDirectory;
    byId("download-dir").title = selectedDirectory;
  } catch {
    byId("download-dir").textContent = "Choose a folder";
  }
}

byId("choose-file").addEventListener("click", async () => {
  try {
    const path = await open({ multiple: false, directory: false, title: "Choose a file to share" });
    if (!path || Array.isArray(path)) return;
    const button = byId("choose-file");
    setBusy(button, true, "Preparing secure invite…");
    let fileName = path.split(/[\\/]/).filter(Boolean).at(-1) || "shared-file";
    try { fileName = decodeURIComponent(fileName); } catch {}
    const invite = await invoke("start_share", { filePath: path, fileName });
    activeShare = true;
    byId("shared-file-name").textContent = invite.fileName;
    byId("invite-text").textContent = invite.invite;
    byId("share-result").classList.remove("hidden");
    button.querySelector("span:first-child").textContent = "Choose another file";
    notify("Your one-time invite is ready.");
  } catch (error) {
    notify(errorMessage(error), "error");
  } finally {
    if (!activeShare) button.querySelector("span:first-child").textContent = "Choose a file";
    setBusy(byId("choose-file"), false);
  }
});

byId("stop-share").addEventListener("click", async () => {
  try {
    await invoke("stop_share");
    activeShare = false;
    byId("share-result").classList.add("hidden");
    byId("choose-file").querySelector("span:first-child").textContent = "Choose a file";
    notify("Sharing stopped. The invite no longer works.");
  } catch (error) {
    notify(errorMessage(error), "error");
  }
});

byId("copy-invite").addEventListener("click", async () => {
  try {
    await navigator.clipboard.writeText(byId("invite-text").textContent);
    notify("Invite copied to clipboard.");
  } catch {
    notify("Clipboard access was unavailable. Select and copy the invite text.", "error");
  }
});

byId("choose-folder").addEventListener("click", async () => {
  try {
    const directory = await open({ directory: true, multiple: false, title: "Choose where received files are saved" });
    if (!directory || Array.isArray(directory)) return;
    selectedDirectory = directory;
    byId("download-dir").textContent = directory.split(/[\\/]/).filter(Boolean).at(-1) || directory;
    byId("download-dir").title = directory;
  } catch (error) {
    notify(errorMessage(error), "error");
  }
});

byId("receive-file").addEventListener("click", async () => {
  const invite = byId("invite-input").value.trim();
  if (!invite) {
    notify("Paste the invite from the sending device first.", "error");
    byId("invite-input").focus();
    return;
  }
  if (!isAndroid && !selectedDirectory) {
    notify("Choose a folder for the received file.", "error");
    return;
  }
  const button = byId("receive-file");
  setBusy(button, true, pendingDownload ? "Preparing save…" : "Downloading securely…");
  try {
    if (pendingDownload && pendingDownload.invite !== invite) {
      await invoke("cancel_download", { downloadId: pendingDownload.downloadId });
      pendingDownload = null;
    }
    setBusy(button, true, pendingDownload ? "Choose save location…" : "Downloading securely…");
    const suggestedName = readInviteFileName(invite);
    if (!suggestedName) {
      notify("The invite is not valid. Copy it again from the sending device.", "error");
      return;
    }
    const defaultName = suggestedName
      .replace(/[\\/:*?"<>|\u0000-\u001f]/g, "_")
      .replace(/^\.+$/, "received-file")
      .slice(0, 180) || "received-file";
    const separator = selectedDirectory?.includes("\\") ? "\\" : "/";
    const defaultPath = !isAndroid && selectedDirectory
      ? `${selectedDirectory.replace(/[\\/]$/, "")}${separator}${defaultName}`
      : defaultName;
    if (!pendingDownload) {
      const downloaded = await invoke("download_share", { invite });
      pendingDownload = { ...downloaded, invite };
    }
    setBusy(button, true, "Choose save location…");
    const destination = await save({ defaultPath, title: "Save received file" });
    if (!destination) {
      notify("The file is verified. Tap Save verified file to choose a location.");
      return;
    }
    const result = await invoke("save_received_file", {
      downloadId: pendingDownload.downloadId,
      destination,
    });
    pendingDownload = null;
    byId("invite-input").value = "";
    notify(`Received ${result.fileName} (${formatBytes(result.bytesWritten)}).`);
  } catch (error) {
    notify(errorMessage(error), "error");
  } finally {
    setBusy(button, false);
    button.querySelector("span:first-child").textContent = pendingDownload
      ? "Save verified file"
      : "Receive file";
  }
});

function readInviteFileName(invite) {
  try {
    const payload = invite.slice("NOVA1:".length).replaceAll("-", "+").replaceAll("_", "/");
    const padded = payload.padEnd(Math.ceil(payload.length / 4) * 4, "=");
    const bytes = Uint8Array.from(atob(padded), (character) => character.charCodeAt(0));
    return JSON.parse(new TextDecoder().decode(bytes)).fileName;
  } catch {
    return null;
  }
}

byId("help-button").addEventListener("click", () => byId("about-dialog").showModal());
byId("close-about").addEventListener("click", () => byId("about-dialog").close());
byId("about-dialog").addEventListener("click", (event) => {
  if (event.target === byId("about-dialog")) byId("about-dialog").close();
});

function formatBytes(bytes) {
  if (bytes < 1024) return `${bytes} B`;
  const units = ["KB", "MB", "GB", "TB"];
  let amount = bytes / 1024;
  let unit = units[0];
  for (let i = 1; amount >= 1024 && i < units.length; i += 1) {
    amount /= 1024;
    unit = units[i];
  }
  return `${amount.toFixed(amount >= 100 ? 0 : 1)} ${unit}`;
}

window.addEventListener("beforeunload", () => {
  if (activeShare) invoke("stop_share").catch(() => {});
});
loadDefaultDirectory();
