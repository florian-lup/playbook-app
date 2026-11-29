; Installer/uninstaller hooks for Playbook.
; Keep the credential targets in sync with src-tauri/src/auth/keychain.rs:
; keyring windows-native stores Entry::new(service, account) as "{account}.{service}".
; A large session continues in the numbered accounts ".1" to ".3" (MAX_PARTS - 1).

!macro NSIS_HOOK_POSTINSTALL
  ; Advance past the InstFiles page without requiring "Next"
  ; (same mechanism Tauri uses for passive installs).
  SetAutoClose true
!macroend

!macro NSIS_HOOK_POSTUNINSTALL
  ; App data wipe is handled by Tauri when "Delete app data" is checked
  ; ($APPDATA\$BUNDLEID, $LOCALAPPDATA\$BUNDLEID, related registry keys).
  ; Also remove the auth session from Windows Credential Manager.
  ${If} $DeleteAppDataCheckboxState = 1
    ; CRED_TYPE_GENERIC = 1
    System::Call 'advapi32::CredDeleteW(w "supabase_session.com.playbook.app", i 1, i 0)'
    System::Call 'advapi32::CredDeleteW(w "supabase_session.1.com.playbook.app", i 1, i 0)'
    System::Call 'advapi32::CredDeleteW(w "supabase_session.2.com.playbook.app", i 1, i 0)'
    System::Call 'advapi32::CredDeleteW(w "supabase_session.3.com.playbook.app", i 1, i 0)'
  ${EndIf}

  ; Close the uninstaller when done (no finish page on uninstall).
  SetAutoClose true
!macroend
