import { useCallback, useEffect, useRef, useState } from "react";
import { Button } from "@/components/Button";
import { ControlRow, Input, Switch } from "@/components/Controls";
import { Icon } from "@/components/Icon";
import Modal from "@/components/Modal";
import SegmentedControl from "@/components/SegmentedControl";
import { useT } from "@/i18n/i18n";
import { notify } from "@/notifications/service";
import { ipc, type MitmModule, type MitmView } from "@/services/ipc";
import "./Mitm.css";

export default function MitmPage({
  importOpen,
  onImportClose,
}: {
  importOpen: boolean;
  onImportClose: () => void;
}) {
  const t = useT();
  const [view, setView] = useState<MitmView | null>(null);
  const [hostsDraft, setHostsDraft] = useState("");
  const [busy, setBusy] = useState<string | null>(null);
  const [importMode, setImportMode] = useState<"url" | "paste">("url");
  const [importName, setImportName] = useState("");
  const [importUrl, setImportUrl] = useState("");
  const [importContent, setImportContent] = useState("");
  const [editing, setEditing] = useState<MitmModule | null>(null);
  const [editName, setEditName] = useState("");
  const [editContent, setEditContent] = useState("");
  const mounted = useRef(false);

  const load = useCallback(async () => {
    try {
      const next = await ipc.mitmGet();
      if (!mounted.current) return;
      setView(next);
      setHostsDraft(next.config.hostnames.join("\n"));
    } catch (e) {
      if (mounted.current) notify.error(e, "mitm-read");
    }
  }, []);

  useEffect(() => {
    mounted.current = true;
    void load();
    return () => {
      mounted.current = false;
    };
  }, [load]);

  const saveSettings = async (patch: Partial<MitmView["config"]> & { hostnames?: string[] }) => {
    if (!view || busy) return;
    setBusy("settings");
    try {
      const next = await ipc.mitmSaveSettings({
        enable: patch.enable ?? view.config.enable,
        decryptTls: patch.decrypt_tls ?? view.config.decrypt_tls,
        skipServerCertVerify:
          patch.skip_server_cert_verify ?? view.config.skip_server_cert_verify,
        h2: patch.h2 ?? view.config.h2,
        autoQuicBlock: patch.auto_quic_block ?? view.config.auto_quic_block,
        hostnames: patch.hostnames ?? view.config.hostnames,
      });
      if (mounted.current) {
        setView(next);
        setHostsDraft(next.config.hostnames.join("\n"));
      }
      notify.success(t("mitm.saved"), "mitm-settings");
    } catch (e) {
      notify.error(e, "mitm-settings");
    } finally {
      if (mounted.current) setBusy(null);
    }
  };

  const handleGenerateCa = async () => {
    if (busy) return;
    setBusy("ca-gen");
    try {
      const ca = await ipc.mitmGenerateCa();
      if (mounted.current) {
        setView((cur) => (cur ? { ...cur, ca } : cur));
      }
      notify.success(t("mitm.caGenerated"), "mitm-ca");
    } catch (e) {
      notify.error(e, "mitm-ca");
    } finally {
      if (mounted.current) setBusy(null);
    }
  };

  const handleTrustCa = async () => {
    if (busy) return;
    setBusy("ca-trust");
    try {
      const ca = await ipc.mitmTrustCa();
      if (mounted.current) {
        setView((cur) => (cur ? { ...cur, ca } : cur));
      }
      notify.success(t("mitm.caTrustedDone"), "mitm-ca-trust");
    } catch (e) {
      notify.error(e, "mitm-ca-trust");
    } finally {
      if (mounted.current) setBusy(null);
    }
  };

  const handleExportCa = async () => {
    if (busy) return;
    setBusy("ca-export");
    try {
      const saved = await ipc.mitmExportCa();
      if (saved) notify.success(t("mitm.caExported"), "mitm-ca-export");
    } catch (e) {
      notify.error(e, "mitm-ca-export");
    } finally {
      if (mounted.current) setBusy(null);
    }
  };

  const handlePickFile = async () => {
    if (busy) return;
    setBusy("pick-file");
    try {
      const added = await ipc.mitmPickAndImportFile();
      if (added) {
        notify.success(t("mitm.imported"), "mitm-import");
        await load();
        onImportClose();
      }
    } catch (e) {
      notify.error(e, "mitm-import");
    } finally {
      if (mounted.current) setBusy(null);
    }
  };

  const handleImportSubmit = async () => {
    if (busy) return;
    setBusy("import");
    try {
      if (importMode === "url") {
        await ipc.mitmImportUrl(importUrl.trim(), importName.trim() || undefined);
      } else {
        await ipc.mitmImportContent(importName.trim(), importContent);
      }
      notify.success(t("mitm.imported"), "mitm-import");
      if (mounted.current) {
        setImportName("");
        setImportUrl("");
        setImportContent("");
      }
      await load();
      onImportClose();
    } catch (e) {
      notify.error(e, "mitm-import");
    } finally {
      if (mounted.current) setBusy(null);
    }
  };

  const handleToggleModule = async (mod: MitmModule, enabled: boolean) => {
    if (busy) return;
    setBusy(`toggle-${mod.id}`);
    try {
      await ipc.mitmToggleModule(mod.id, enabled);
      await load();
    } catch (e) {
      notify.error(e, "mitm-toggle");
    } finally {
      if (mounted.current) setBusy(null);
    }
  };

  const handleUpdateModule = async (mod: MitmModule) => {
    if (busy) return;
    setBusy(`update-${mod.id}`);
    try {
      await ipc.mitmUpdateModule(mod.id);
      notify.success(t("mitm.updated"), "mitm-update");
      await load();
    } catch (e) {
      notify.error(e, "mitm-update");
      await load();
    } finally {
      if (mounted.current) setBusy(null);
    }
  };

  const handleRemoveModule = async (mod: MitmModule) => {
    if (busy) return;
    setBusy(`remove-${mod.id}`);
    try {
      await ipc.mitmRemoveModule(mod.id);
      notify.success(t("mitm.removed"), "mitm-remove");
      await load();
    } catch (e) {
      notify.error(e, "mitm-remove");
    } finally {
      if (mounted.current) setBusy(null);
    }
  };

  const handleSaveEdit = async () => {
    if (!editing || busy) return;
    setBusy(`edit-${editing.id}`);
    try {
      await ipc.mitmUpdateModuleContent(editing.id, editName, editContent);
      notify.success(t("mitm.updated"), "mitm-edit");
      if (mounted.current) setEditing(null);
      await load();
    } catch (e) {
      notify.error(e, "mitm-edit");
    } finally {
      if (mounted.current) setBusy(null);
    }
  };

  if (!view) return null;

  const { config, ca } = view;
  const hostsDirty = hostsDraft !== config.hostnames.join("\n");
  const caHint = !ca.exists
    ? t("mitm.caMissing")
    : ca.trusted
      ? t("mitm.caReadyTrusted", { fp: ca.fingerprint.slice(0, 16) })
      : t("mitm.caReadyUntrusted", { fp: ca.fingerprint.slice(0, 16) });
  const isWindows = navigator.userAgent.includes("Windows");

  return (
    <div className="cb-mitm-page">
      <section className="cb-mitm-section">
        <div className="cb-mitm-section-head">
          <div className="cb-mitm-section-title">
            <h2>{t("mitm.sectionEngine")}</h2>
            {ca.exists && (
              <span
                className="cb-mitm-status-badge"
                data-state={ca.trusted ? "ok" : "warn"}
              >
                {ca.trusted ? t("mitm.caReadyTrusted", { fp: ca.fingerprint.slice(0, 12) }) : t("mitm.caReadyUntrusted", { fp: ca.fingerprint.slice(0, 12) })}
              </span>
            )}
          </div>
        </div>
        <div className="cb-rows cb-mitm-rows">
          <ControlRow label={t("mitm.enable")} hint={t("mitm.enableHint")}>
            <Switch
              checked={config.enable}
              disabled={busy !== null}
              onChange={(checked) => void saveSettings({ enable: checked })}
            />
          </ControlRow>
          <ControlRow label={t("mitm.decryptTls")} hint={t("mitm.decryptTlsHint")}>
            <Switch
              checked={config.decrypt_tls}
              disabled={busy !== null}
              onChange={(checked) => void saveSettings({ decrypt_tls: checked })}
            />
          </ControlRow>
          <ControlRow label={t("mitm.caTitle")} hint={caHint}>
            <div className="cb-mitm-ca-actions">
              <Button
                size="small"
                variant={ca.exists ? undefined : "primary"}
                loading={busy === "ca-gen"}
                disabled={busy !== null}
                onClick={() => void handleGenerateCa()}
              >
                {t(ca.exists ? "mitm.caRegenerate" : "mitm.caGenerate")}
              </Button>
              {ca.exists && isWindows && !ca.trusted && (
                <Button
                  size="small"
                  variant="primary"
                  loading={busy === "ca-trust"}
                  disabled={busy !== null}
                  onClick={() => void handleTrustCa()}
                >
                  {t("mitm.caTrust")}
                </Button>
              )}
              {ca.exists && (
                <Button
                  size="small"
                  loading={busy === "ca-export"}
                  disabled={busy !== null}
                  onClick={() => void handleExportCa()}
                >
                  {t("mitm.caExport")}
                </Button>
              )}
            </div>
          </ControlRow>
          <ControlRow label={t("mitm.autoQuicBlock")} hint={t("mitm.autoQuicBlockHint")}>
            <Switch
              checked={config.auto_quic_block}
              disabled={busy !== null}
              onChange={(checked) => void saveSettings({ auto_quic_block: checked })}
            />
          </ControlRow>
          <ControlRow label={t("mitm.h2")} hint={t("mitm.h2Hint")}>
            <Switch
              checked={config.h2}
              disabled={busy !== null}
              onChange={(checked) => void saveSettings({ h2: checked })}
            />
          </ControlRow>
          <ControlRow label={t("mitm.skipVerify")} hint={t("mitm.skipVerifyHint")}>
            <Switch
              checked={config.skip_server_cert_verify}
              disabled={busy !== null}
              onChange={(checked) => void saveSettings({ skip_server_cert_verify: checked })}
            />
          </ControlRow>
          <div className="cb-mitm-hosts-block">
            <div className="cb-mitm-hosts-head">
              <div>
                <div>{t("mitm.hostnames")}</div>
                <p>{t("mitm.hostnamesHint")}</p>
              </div>
              <Button
                size="small"
                variant="primary"
                loading={busy === "settings"}
                disabled={busy !== null || !hostsDirty}
                onClick={() => void saveSettings({ hostnames: [hostsDraft] })}
              >
                {t("mitm.save")}
              </Button>
            </div>
            <textarea
              className="cb-mitm-textarea cb-selectable"
              aria-label={t("mitm.hostnames")}
              value={hostsDraft}
              placeholder={t("mitm.hostnamesPlaceholder")}
              disabled={busy !== null}
              onChange={(e) => setHostsDraft(e.target.value)}
            />
          </div>
        </div>
      </section>

      <section className="cb-mitm-section">
        <div className="cb-mitm-section-head">
          <div>
            <div className="cb-mitm-section-title">
              <h2>{t("mitm.modulesTitle")}</h2>
              <span className="cb-badge gray cb-mono">{config.modules.length}</span>
            </div>
            <p className="cb-mitm-section-desc">{t("mitm.modulesDesc")}</p>
          </div>
          <div className="cb-mitm-section-actions">
            <Button
              size="small"
              loading={busy === "pick-file"}
              disabled={busy !== null}
              onClick={() => void handlePickFile()}
            >
              {t("mitm.pickFile")}
            </Button>
          </div>
        </div>

        {config.modules.length === 0 ? (
          <div className="cb-mitm-empty">
            <Icon name="shield" size={24} />
            <h3>{t("mitm.emptyTitle")}</h3>
            <p>{t("mitm.emptyHint")}</p>
          </div>
        ) : (
          <div className="cb-rows cb-mitm-rows">
            {config.modules.map((mod) => (
              <div key={mod.id} className="cb-mitm-module-row">
                <div className="cb-mitm-module-main">
                  <div className="cb-mitm-module-title">
                    <strong>{mod.name}</strong>
                    <span className="cb-badge gray">
                      {mod.kind === "url" ? t("mitm.kindUrl") : t("mitm.kindLocal")}
                    </span>
                    {mod.warnings && mod.warnings.length > 0 && (
                      <span className="cb-mitm-status-badge" data-state="warn">
                        {t("mitm.warnings", { n: mod.warnings.length })}
                      </span>
                    )}
                  </div>
                  <div className="cb-mitm-module-meta">
                    {mod.url && <span className="cb-mitm-module-url cb-selectable">{mod.url}</span>}
                    {mod.last_updated && (
                      <span>{new Date(mod.last_updated * 1000).toLocaleString()}</span>
                    )}
                  </div>
                  {mod.last_error && <p className="cb-mitm-error">{mod.last_error}</p>}
                  {mod.warnings && mod.warnings.length > 0 && (
                    <details className="cb-mitm-warnings">
                      <summary>{t("mitm.warnings", { n: mod.warnings.length })}</summary>
                      <ul>
                        {mod.warnings.map((w, idx) => (
                          <li key={idx}>{w}</li>
                        ))}
                      </ul>
                    </details>
                  )}
                </div>
                <div className="cb-mitm-module-actions">
                  {mod.kind === "url" && (
                    <Button
                      size="small"
                      loading={busy === `update-${mod.id}`}
                      disabled={busy !== null}
                      onClick={() => void handleUpdateModule(mod)}
                    >
                      {t("mitm.update")}
                    </Button>
                  )}
                  <Button
                    size="small"
                    disabled={busy !== null}
                    onClick={() => {
                      setEditing(mod);
                      setEditName(mod.name);
                      setEditContent(mod.content);
                    }}
                  >
                    {t("mitm.edit")}
                  </Button>
                  <Button
                    size="small"
                    tone="danger"
                    loading={busy === `remove-${mod.id}`}
                    disabled={busy !== null}
                    onClick={() => void handleRemoveModule(mod)}
                  >
                    {t("mitm.remove")}
                  </Button>
                  <Switch
                    checked={mod.enabled}
                    disabled={busy !== null}
                    onChange={(enabled) => void handleToggleModule(mod, enabled)}
                  />
                </div>
              </div>
            ))}
          </div>
        )}
      </section>

      <Modal
        open={importOpen}
        title={t("mitm.importBtn")}
        closeDisabled={busy === "import" || busy === "pick-file"}
        onCancel={onImportClose}
        footer={
          <div className="actions">
            <Button
              disabled={busy !== null}
              loading={busy === "pick-file"}
              onClick={() => void handlePickFile()}
            >
              {t("mitm.pickFile")}
            </Button>
            <Button disabled={busy !== null} onClick={onImportClose}>
              {t("ov.cancel")}
            </Button>
            <Button
              variant="primary"
              loading={busy === "import"}
              disabled={
                busy !== null ||
                (importMode === "url" ? !importUrl.trim() : !importContent.trim())
              }
              onClick={() => void handleImportSubmit()}
            >
              {t("mitm.importBtn")}
            </Button>
          </div>
        }
      >
        <div className="cb-mitm-modal-form">
          <SegmentedControl
            size="compact"
            label={t("mitm.importBtn")}
            value={importMode}
            onChange={setImportMode}
            options={[
              { value: "url", label: t("mitm.modeUrl") },
              { value: "paste", label: t("mitm.modePaste") },
            ]}
          />
          <div className="cb-mitm-field">
            <label htmlFor="cb-mitm-mod-name">{t("mitm.moduleName")}</label>
            <Input
              id="cb-mitm-mod-name"
              value={importName}
              placeholder={t("mitm.moduleNamePlaceholder")}
              disabled={busy !== null}
              onChange={(e) => setImportName(e.target.value)}
            />
          </div>
          {importMode === "url" ? (
            <div className="cb-mitm-field">
              <label htmlFor="cb-mitm-mod-url">{t("mitm.moduleUrl")}</label>
              <Input
                id="cb-mitm-mod-url"
                value={importUrl}
                placeholder={t("mitm.moduleUrlPlaceholder")}
                disabled={busy !== null}
                onChange={(e) => setImportUrl(e.target.value)}
              />
            </div>
          ) : (
            <div className="cb-mitm-field">
              <label htmlFor="cb-mitm-mod-content">{t("mitm.moduleContent")}</label>
              <textarea
                id="cb-mitm-mod-content"
                className="cb-mitm-textarea cb-mitm-code cb-selectable"
                value={importContent}
                placeholder={t("mitm.moduleContentPlaceholder")}
                disabled={busy !== null}
                onChange={(e) => setImportContent(e.target.value)}
              />
            </div>
          )}
        </div>
      </Modal>

      <Modal
        open={editing !== null}
        title={t("mitm.editTitle")}
        width={680}
        closeDisabled={busy !== null}
        onCancel={() => setEditing(null)}
        onOk={handleSaveEdit}
        okText={t("pr.save")}
        confirmLoading={editing !== null && busy === `edit-${editing.id}`}
      >
        <div className="cb-mitm-modal-form">
          <div className="cb-mitm-field">
            <label htmlFor="cb-mitm-edit-name">{t("mitm.moduleName")}</label>
            <Input
              id="cb-mitm-edit-name"
              value={editName}
              disabled={busy !== null}
              onChange={(e) => setEditName(e.target.value)}
            />
          </div>
          <div className="cb-mitm-field">
            <label htmlFor="cb-mitm-edit-content">{t("mitm.moduleContent")}</label>
            <textarea
              id="cb-mitm-edit-content"
              className="cb-mitm-textarea cb-mitm-code cb-selectable"
              value={editContent}
              disabled={busy !== null}
              onChange={(e) => setEditContent(e.target.value)}
            />
          </div>
        </div>
      </Modal>
    </div>
  );
}
