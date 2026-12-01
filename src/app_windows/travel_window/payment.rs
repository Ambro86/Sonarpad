use super::*;
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance};
use windows::Win32::UI::Accessibility::*;
use windows::Win32::UI::WindowsAndMessaging::GetForegroundWindow;
use windows::core::VARIANT;

impl Flow {
    pub fn payment(&mut self) -> TravelResult<()> {
        let address = self.api.checkout.clone().ok_or("linkError")?;
        let choices = vec![
            ("paypal".into(), "PayPal".into()),
            ("site".into(), self.t("openCheckout").into()),
        ];
        let choice = self.choose(
            self.t("paymentChoice"),
            choices,
            &[("edit", self.t("editData"))],
            self.t("paymentChoiceHelp"),
        )?;
        if choice == "edit" {
            return Err("edit".into());
        }
        crate::audio_utils::open_url_in_browser(&address)?;
        if choice == "paypal" {
            let com = crate::com_guard::ComGuard::new_mta();
            if com.is_ok()
                && let Ok(uia) = unsafe {
                    CoCreateInstance::<_, IUIAutomation>(&CUIAutomation, None, CLSCTX_INPROC_SERVER)
                }
            {
                let start = std::time::Instant::now();
                while start.elapsed() < Duration::from_secs(90)
                    && !self.closed.load(Ordering::Acquire)
                {
                    if select_paypal(&uia, &address).unwrap_or(false) {
                        return Ok(());
                    }
                    std::thread::sleep(Duration::from_millis(650));
                }
            }
            if !self.closed.load(Ordering::Acquire) {
                self.ok(self.t("paymentChoice"), self.t("paymentSelectOnSite"), "OK")?;
            }
        }
        Ok(())
    }
}
// Only operate on the selected booking's top-level checkout document. The
// SelectionItem pattern cannot submit an order or invoke the PayPal pay button.
fn select_paypal(uia: &IUIAutomation, address: &str) -> windows::core::Result<bool> {
    unsafe {
        let foreground = GetForegroundWindow();
        let mut class = [0u16; 80];
        let n = windows::Win32::UI::WindowsAndMessaging::GetClassNameW(foreground, &mut class);
        if !matches!(
            String::from_utf16_lossy(&class[..n as usize]).as_str(),
            "Chrome_WidgetWin_1" | "MozillaWindowClass" | "ApplicationFrameWindow"
        ) {
            return Ok(false);
        }
        let root = uia.ElementFromHandle(foreground)?;
        let doc_type = uia.CreatePropertyCondition(
            UIA_ControlTypePropertyId,
            &VARIANT::from(UIA_DocumentControlTypeId.0),
        )?;
        let docs = root.FindAll(TreeScope_Descendants, &doc_type)?;
        for index in 0..docs.Length()? {
            let doc = docs.GetElement(index)?;
            let Ok(value) =
                doc.GetCurrentPatternAs::<IUIAutomationValuePattern>(UIA_ValuePatternId)
            else {
                continue;
            };
            let same_booking = || -> bool {
                let Ok(url) = value.CurrentValue() else {
                    return false;
                };
                let (Ok(actual), Ok(wanted)) =
                    (url::Url::parse(&url.to_string()), url::Url::parse(address))
                else {
                    return false;
                };
                actual.origin() == wanted.origin()
                    && actual.path().trim_end_matches('/') == wanted.path().trim_end_matches('/')
                    && actual.path().trim_end_matches('/').ends_with("/checkout")
            };
            if !same_booking() {
                continue;
            }
            let kind = uia.CreatePropertyCondition(
                UIA_ControlTypePropertyId,
                &VARIANT::from(UIA_RadioButtonControlTypeId.0),
            )?;
            let name = uia.CreatePropertyCondition(UIA_NamePropertyId, &VARIANT::from("PayPal"))?;
            let condition = uia.CreateAndCondition(&kind, &name)?;
            let radios = doc.FindAll(TreeScope_Descendants, &condition)?;
            if radios.Length()? != 1 {
                return Ok(false);
            }
            let radio = radios.GetElement(0)?;
            if !radio.CurrentIsEnabled()?.as_bool()
                || GetForegroundWindow() != foreground
                || !same_booking()
            {
                return Ok(false);
            }
            let selection: IUIAutomationSelectionItemPattern =
                radio.GetCurrentPatternAs(UIA_SelectionItemPatternId)?;
            if !selection.CurrentIsSelected()?.as_bool() {
                selection.Select()?;
            }
            return Ok(selection.CurrentIsSelected()?.as_bool());
        }
        Ok(false)
    }
}
