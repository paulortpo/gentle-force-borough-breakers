// Minimal imm32 stubs so the GNU toolchain can link miniquad without libimm32.a (IME is unused by the game).
#[no_mangle]
pub extern "system" fn ImmActivateLayout() -> isize { 0 }
#[no_mangle]
pub extern "system" fn ImmAssociateContext() -> isize { 0 }
#[no_mangle]
pub extern "system" fn ImmAssociateContextEx() -> isize { 0 }
#[no_mangle]
pub extern "system" fn ImmConfigureIMEA() -> isize { 0 }
#[no_mangle]
pub extern "system" fn ImmConfigureIMEW() -> isize { 0 }
#[no_mangle]
pub extern "system" fn ImmCreateContext() -> isize { 0 }
#[no_mangle]
pub extern "system" fn ImmCreateIMCC() -> isize { 0 }
#[no_mangle]
pub extern "system" fn ImmCreateSoftKeyboard() -> isize { 0 }
#[no_mangle]
pub extern "system" fn ImmDestroyContext() -> isize { 0 }
#[no_mangle]
pub extern "system" fn ImmDestroyIMCC() -> isize { 0 }
#[no_mangle]
pub extern "system" fn ImmDestroySoftKeyboard() -> isize { 0 }
#[no_mangle]
pub extern "system" fn ImmDisableIME() -> isize { 0 }
#[no_mangle]
pub extern "system" fn ImmEnumRegisterWordA() -> isize { 0 }
#[no_mangle]
pub extern "system" fn ImmEnumRegisterWordW() -> isize { 0 }
#[no_mangle]
pub extern "system" fn ImmEscapeA() -> isize { 0 }
#[no_mangle]
pub extern "system" fn ImmEscapeW() -> isize { 0 }
#[no_mangle]
pub extern "system" fn ImmFreeLayout() -> isize { 0 }
#[no_mangle]
pub extern "system" fn ImmGenerateMessage() -> isize { 0 }
#[no_mangle]
pub extern "system" fn ImmGetCandidateListA() -> isize { 0 }
#[no_mangle]
pub extern "system" fn ImmGetCandidateListW() -> isize { 0 }
#[no_mangle]
pub extern "system" fn ImmGetCandidateListCountA() -> isize { 0 }
#[no_mangle]
pub extern "system" fn ImmGetCandidateListCountW() -> isize { 0 }
#[no_mangle]
pub extern "system" fn ImmGetCandidateWindow() -> isize { 0 }
#[no_mangle]
pub extern "system" fn ImmGetCompositionFontA() -> isize { 0 }
#[no_mangle]
pub extern "system" fn ImmGetCompositionFontW() -> isize { 0 }
#[no_mangle]
pub extern "system" fn ImmGetCompositionStringA() -> isize { 0 }
#[no_mangle]
pub extern "system" fn ImmGetCompositionStringW() -> isize { 0 }
#[no_mangle]
pub extern "system" fn ImmGetCompositionWindow() -> isize { 0 }
#[no_mangle]
pub extern "system" fn ImmGetContext() -> isize { 0 }
#[no_mangle]
pub extern "system" fn ImmGetConversionListA() -> isize { 0 }
#[no_mangle]
pub extern "system" fn ImmGetConversionListW() -> isize { 0 }
#[no_mangle]
pub extern "system" fn ImmGetConversionStatus() -> isize { 0 }
#[no_mangle]
pub extern "system" fn ImmGetDefaultIMEWnd() -> isize { 0 }
#[no_mangle]
pub extern "system" fn ImmGetDescriptionA() -> isize { 0 }
#[no_mangle]
pub extern "system" fn ImmGetDescriptionW() -> isize { 0 }
#[no_mangle]
pub extern "system" fn ImmGetGuideLineA() -> isize { 0 }
#[no_mangle]
pub extern "system" fn ImmGetGuideLineW() -> isize { 0 }
#[no_mangle]
pub extern "system" fn ImmGetHotKey() -> isize { 0 }
#[no_mangle]
pub extern "system" fn ImmGetIMEFileNameA() -> isize { 0 }
#[no_mangle]
pub extern "system" fn ImmGetIMEFileNameW() -> isize { 0 }
#[no_mangle]
pub extern "system" fn ImmGetImeMenuItemsA() -> isize { 0 }
#[no_mangle]
pub extern "system" fn ImmGetImeMenuItemsW() -> isize { 0 }
#[no_mangle]
pub extern "system" fn ImmGetOpenStatus() -> isize { 0 }
#[no_mangle]
pub extern "system" fn ImmGetProperty() -> isize { 0 }
#[no_mangle]
pub extern "system" fn ImmGetRegisterWordStyleA() -> isize { 0 }
#[no_mangle]
pub extern "system" fn ImmGetRegisterWordStyleW() -> isize { 0 }
#[no_mangle]
pub extern "system" fn ImmGetStatusWindowPos() -> isize { 0 }
#[no_mangle]
pub extern "system" fn ImmGetVirtualKey() -> isize { 0 }
#[no_mangle]
pub extern "system" fn ImmInstallIMEA() -> isize { 0 }
#[no_mangle]
pub extern "system" fn ImmInstallIMEW() -> isize { 0 }
#[no_mangle]
pub extern "system" fn ImmIsIME() -> isize { 0 }
#[no_mangle]
pub extern "system" fn ImmIsUIMessageA() -> isize { 0 }
#[no_mangle]
pub extern "system" fn ImmIsUIMessageW() -> isize { 0 }
#[no_mangle]
pub extern "system" fn ImmLoadLayout() -> isize { 0 }
#[no_mangle]
pub extern "system" fn ImmLockIMC() -> isize { 0 }
#[no_mangle]
pub extern "system" fn ImmLockIMCC() -> isize { 0 }
#[no_mangle]
pub extern "system" fn ImmNotifyIME() -> isize { 0 }
#[no_mangle]
pub extern "system" fn ImmPutImeMenuItemsIntoMimeData() -> isize { 0 }
#[no_mangle]
pub extern "system" fn ImmRegisterWordA() -> isize { 0 }
#[no_mangle]
pub extern "system" fn ImmRegisterWordW() -> isize { 0 }
#[no_mangle]
pub extern "system" fn ImmReleaseContext() -> isize { 0 }
#[no_mangle]
pub extern "system" fn ImmRemoveFrom16Queue() -> isize { 0 }
#[no_mangle]
pub extern "system" fn ImmRemoveRegisterWordEnumContext() -> isize { 0 }
#[no_mangle]
pub extern "system" fn ImmRequestMessageA() -> isize { 0 }
#[no_mangle]
pub extern "system" fn ImmRequestMessageW() -> isize { 0 }
#[no_mangle]
pub extern "system" fn ImmReSizeIMCC() -> isize { 0 }
#[no_mangle]
pub extern "system" fn ImmRegisterClient() -> isize { 0 }
#[no_mangle]
pub extern "system" fn ImmSetActiveContext() -> isize { 0 }
#[no_mangle]
pub extern "system" fn ImmSetCandidateWindow() -> isize { 0 }
#[no_mangle]
pub extern "system" fn ImmSetCompositionFontA() -> isize { 0 }
#[no_mangle]
pub extern "system" fn ImmSetCompositionFontW() -> isize { 0 }
#[no_mangle]
pub extern "system" fn ImmSetCompositionStringA() -> isize { 0 }
#[no_mangle]
pub extern "system" fn ImmSetCompositionStringW() -> isize { 0 }
#[no_mangle]
pub extern "system" fn ImmSetCompositionWindow() -> isize { 0 }
#[no_mangle]
pub extern "system" fn ImmSetConversionStatus() -> isize { 0 }
#[no_mangle]
pub extern "system" fn ImmSetHotKey() -> isize { 0 }
#[no_mangle]
pub extern "system" fn ImmSetOpenStatus() -> isize { 0 }
#[no_mangle]
pub extern "system" fn ImmSetStatusWindowPos() -> isize { 0 }
#[no_mangle]
pub extern "system" fn ImmShowSoftKeyboard() -> isize { 0 }
#[no_mangle]
pub extern "system" fn ImmSimulateHotKey() -> isize { 0 }
#[no_mangle]
pub extern "system" fn ImmSystemParameterChanged() -> isize { 0 }
#[no_mangle]
pub extern "system" fn ImmUnlockIMC() -> isize { 0 }
#[no_mangle]
pub extern "system" fn ImmUnlockIMCC() -> isize { 0 }
#[no_mangle]
pub extern "system" fn ImmUnloadLayout() -> isize { 0 }
#[no_mangle]
pub extern "system" fn ImmUnregisterWordA() -> isize { 0 }
#[no_mangle]
pub extern "system" fn ImmUnregisterWordW() -> isize { 0 }
