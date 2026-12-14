!include "LogicLib.nsh"
!include "FileFunc.nsh"
!define MUI_HEADERIMAGE_RIGHT
!define CROSSBOW_UPGRADE_HELPER "${__FILEDIR__}\prepare-upgrade.ps1"
Var CrossbowReplacingFiles

; Tauri's template does not define this callback. Its File instructions can
; still fail after preflight, for example when another process acquires a lock.
Function .onInstFailed
  ${If} $CrossbowReplacingFiles == 1
    MessageBox MB_ICONSTOP "X-Pilot Crossbow 安装未完成。请关闭正在运行的相关进程，并以管理员身份重新运行安装包覆盖同一安装目录。重新安装不会删除你的订阅和应用设置。" /SD IDOK
  ${EndIf}
FunctionEnd

!macro NSIS_HOOK_PREINSTALL
  ; A LocalSystem service must never execute out of a user-writable directory.
  ; Instead of restricting the install to Program Files, harden ACLs on the
  ; chosen path: strip inherited ACEs and grant SYSTEM/Administrators full
  ; control, Users read-execute only. Files installed afterwards inherit
  ; these ACEs, so the service binaries stay tamper-proof on any NTFS path.
  ; Well-known SIDs keep this locale-independent.
  CreateDirectory "$INSTDIR"
  nsExec::ExecToStack 'icacls.exe "$INSTDIR" /reset /T /Q /C'
  Pop $0
  Pop $1
  nsExec::ExecToStack 'icacls.exe "$INSTDIR" /inheritance:r /grant:r *S-1-5-18:(OI)(CI)F *S-1-5-32-544:(OI)(CI)F *S-1-5-32-545:(OI)(CI)RX'
  Pop $0
  Pop $1
  ${If} $0 != 0
    ; icacls fails on volumes without ACL support (exFAT/FAT32).
    MessageBox MB_ICONSTOP "安装路径必须位于 NTFS 分区，以确保 X-Pilot Crossbow 系统服务文件安全。请选择其他路径。" /SD IDOK
    SetErrorLevel 101
    Abort
  ${EndIf}
  ; The built-in check may return before Windows releases the image mapping.
  ; Close only the app registered against this installation, then verify files
  ; can be opened exclusively before Tauri's first File instruction truncates them.
  !insertmacro CheckIfAppIsRunning "$INSTDIR\crossbow-desktop.exe" "X-Pilot Crossbow"
  ; The same helper owns stopping, file preflight and restoring the old
  ; service on failure. No application file has been replaced at this point.
  InitPluginsDir
  File "/oname=$PLUGINSDIR\prepare-upgrade.ps1" "${CROSSBOW_UPGRADE_HELPER}"
  nsExec::ExecToStack '"$SYSDIR\WindowsPowerShell\v1.0\powershell.exe" -NoProfile -NonInteractive -WindowStyle Hidden -ExecutionPolicy Bypass -File "$PLUGINSDIR\prepare-upgrade.ps1" -InstallDir "$INSTDIR" -StopServiceForUpgrade'
  Pop $0
  Pop $1
  ${If} $0 != 0
    DetailPrint "$1"
    ${If} $0 == 3
      MessageBox MB_ICONSTOP "应用文件尚未替换，但 X-Pilot Crossbow 系统服务无法恢复。请以管理员身份启动 CrossbowService 服务或重新运行安装程序修复。" /SD IDOK
      SetErrorLevel 108
    ${ElseIf} $0 == 2
      MessageBox MB_ICONSTOP "无法停止 X-Pilot Crossbow 系统服务。应用文件尚未替换，请重启 Windows 后重试。" /SD IDOK
      SetErrorLevel 102
    ${Else}
      MessageBox MB_ICONSTOP "X-Pilot Crossbow 文件仍被占用或无法写入。请关闭占用相关文件的程序后重新运行安装程序。" /SD IDOK
      SetErrorLevel 107
    ${EndIf}
    Quit
  ${EndIf}
  StrCpy $CrossbowReplacingFiles 1
!macroend

!macro NSIS_HOOK_POSTINSTALL
  ; Backslash-quoted inner quotes are for sc.exe's Windows argv parser, while
  ; outer quotes keep the complete image path (including spaces) in one argument.
  nsExec::ExecToStack '"$SYSDIR\sc.exe" create CrossbowService binPath= "\"$INSTDIR\crossbow-service.exe\"" start= auto obj= LocalSystem DisplayName= "X-Pilot Crossbow Service"'
  Pop $0
  Pop $1
  ${If} $0 != 0
  ${AndIf} $0 != 1073
    ; 静默安装（/S，winget/CI 沙盒）里服务注册可能被环境策略拒绝——中止会让
    ; 整个安装失败（winget 动态校验连续三次 shellExecute 失败）。应用本体照常
    ; 安装，服务由应用在首次开启 TUN 时自愈（install_elevated）。交互安装
    ; 保留弹窗中止，让用户当场知道。用 GetOptions
    ; 从 $CMDLINE 检测 /S（NSIS 无内置静默检测命令）。
    ${GetOptions} $CMDLINE "/S" $R0
    ${If} ${Errors}
      MessageBox MB_ICONSTOP "无法注册 X-Pilot Crossbow 系统服务 ($0)，请以管理员身份重新运行安装程序。" /SD IDOK
      SetErrorLevel 103
      Abort
    ${EndIf}
  ${EndIf}
  nsExec::ExecToStack '"$SYSDIR\sc.exe" config CrossbowService binPath= "\"$INSTDIR\crossbow-service.exe\"" start= auto obj= LocalSystem DisplayName= "X-Pilot Crossbow Service"'
  Pop $0
  Pop $1
  ${If} $0 != 0
    ${GetOptions} $CMDLINE "/S" $R0
    ${If} ${Errors}
      MessageBox MB_ICONSTOP "无法配置 X-Pilot Crossbow 系统服务 ($0)，请以管理员身份重新运行安装程序修复。" /SD IDOK
      SetErrorLevel 104
      Abort
    ${EndIf}
  ${EndIf}
  nsExec::ExecToStack '"$SYSDIR\sc.exe" start CrossbowService'
  Pop $0
  Pop $1
  ${If} $0 != 0
    ${GetOptions} $CMDLINE "/S" $R0
    ${If} ${Errors}
      MessageBox MB_ICONSTOP "无法启动 X-Pilot Crossbow 系统服务 ($0)，请重新运行安装程序修复。" /SD IDOK
      SetErrorLevel 105
      Abort
    ${EndIf}
  ${EndIf}
!macroend

; #457：仅终止可执行路径归属 Crossbow 的残留内核（安装目录或数据目录）。
; 其他代理客户端的同名 mihomo/sing-box 进程不受影响。归属前缀经环境
; 变量传入，避免 NSIS/PowerShell 双层引号拼接。镜像名覆盖 sidecar 三元组
; 命名（安装目录）与 data 目录下载命名（#233）。
!macro CrossbowKillOwnedCores
  System::Call 'kernel32::SetEnvironmentVariable(t "CB_OWN_PREFIX_1", t "$INSTDIR")'
  System::Call 'kernel32::SetEnvironmentVariable(t "CB_OWN_PREFIX_2", t "$APPDATA\com.richard.crossbow")'
  nsExec::ExecToLog 'powershell.exe -NoProfile -NonInteractive -Command "Get-Process -Name mihomo,mihomo-x86_64-pc-windows-msvc,sing-box,sing-box-x86_64-pc-windows-msvc -ErrorAction SilentlyContinue | Where-Object { $$_.Path -and ($$_.Path.StartsWith($$env:CB_OWN_PREFIX_1) -or $$_.Path.StartsWith($$env:CB_OWN_PREFIX_2)) } | ForEach-Object { Stop-Process -Id $$_.Id -Force }"'
  Pop $0
!macroend

; #457：应用是否在运行（退出码 301 = 运行中）。PowerShell 判定而非解析
; tasklist 文本，避免引入 LogicLib 版本相关的字符串操作。
!macro CrossbowCheckAppRunning
  nsExec::ExecToStack 'powershell.exe -NoProfile -NonInteractive -Command "if (Get-Process crossbow-desktop -ErrorAction SilentlyContinue) { exit 301 } else { exit 0 }"'
  Pop $0
  Pop $1
!macroend

!macro NSIS_HOOK_PREUNINSTALL
  ; #457：此钩子先于 Tauri 模板的 CheckIfAppIsRunning（该提示允许取消）。
  ; 应用在运行 → 不产生任何副作用（取消路径必须零痕迹），拆解统一由
  ; POSTUNINSTALL 兜底。应用未运行 → 之后没有可取消的关闭提示，按既有
  ; 流程拆除：停服务（失败则要求重启）、删服务、按路径归属清理 #233
  ; 残留内核（其他客户端的同名进程因路径不匹配而保留）。
  !insertmacro CrossbowCheckAppRunning
  ${If} $0 == 0
    nsExec::ExecToStack 'powershell.exe -NoProfile -NonInteractive -WindowStyle Hidden -Command "try { $$s=Get-Service CrossbowService -ErrorAction SilentlyContinue; if ($$s) { Stop-Service CrossbowService -ErrorAction Stop; $$s.WaitForStatus([System.ServiceProcess.ServiceControllerStatus]::Stopped,[TimeSpan]::FromSeconds(30)) }; exit 0 } catch { Write-Error $$_.Exception.Message; exit 1 }"'
    Pop $0
    Pop $1
    ${If} $0 != 0
      MessageBox MB_ICONSTOP "无法停止 X-Pilot Crossbow 系统服务，请重启 Windows 后再卸载。" /SD IDOK
      SetErrorLevel 106
      Abort
    ${EndIf}
    nsExec::Exec '"$SYSDIR\sc.exe" delete CrossbowService'
    !insertmacro CrossbowKillOwnedCores
    ; Service-owned config/cache must not survive an uninstall with user secrets.
    RMDir /r "$INSTDIR\service-runtime"
  ${Else}
    DetailPrint "X-Pilot Crossbow is running; teardown waits for the post-uninstall hook."
  ${EndIf}
!macroend

!macro NSIS_HOOK_POSTUNINSTALL
  ; #457：服务停止/删除与残留清理移到文件删除之后——PREUNINSTALL 不再
  ; 提前拆除服务，取消卸载时服务、内核、代理设置保持原状态。
  nsExec::ExecToStack 'powershell.exe -NoProfile -NonInteractive -WindowStyle Hidden -Command "try { $$s=Get-Service CrossbowService -ErrorAction SilentlyContinue; if ($$s) { Stop-Service CrossbowService -ErrorAction Stop; $$s.WaitForStatus([System.ServiceProcess.ServiceControllerStatus]::Stopped,[TimeSpan]::FromSeconds(30)) } ; exit 0 } catch { Write-Error $$_.Exception.Message; exit 1 }"'
  Pop $0
  Pop $1
  nsExec::Exec '"$SYSDIR\sc.exe" delete CrossbowService'
  !insertmacro CrossbowKillOwnedCores
  ; 服务/内核此前随文件删除段执行时仍被进程锁定，Delete 失败会残留；
  ; 停止后已解锁，按已知文件名补删并尝试移除空安装目录。
  Delete "$INSTDIR\crossbow-service.exe"
  Delete "$INSTDIR\mihomo-x86_64-pc-windows-msvc.exe"
  Delete "$INSTDIR\sing-box-x86_64-pc-windows-msvc.exe"
  RMDir /r "$INSTDIR\service-runtime"
  RMDir "$INSTDIR"
  ; %APPDATA% 下 journal（sysproxy-journal.json / tun-proxy-journal.json）
  ; 有意保留：代理恢复未完成时，重装后的 recover_stale 会在归属核对下重试。
!macroend
