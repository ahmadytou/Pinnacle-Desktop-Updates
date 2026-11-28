# Pinnacle ERP — Mac par install karne ka tareeqa

**Pinnacle ERP for macOS: installation guide** (Intel aur Apple Silicon (M1/M2/M3/M4) dono Macs par chalta hai. Requires macOS 10.15 or newer.)

## 1. Install

1. `Pinnacle.ERP_x.y.z_universal.dmg` file download karein. *(Download the .dmg file.)*
2. File par double-click karein. Ek window khulegi.
3. **Pinnacle ERP** icon ko **Applications** folder par drag karein. *(Drag the icon onto Applications.)*
4. Window band kar dein aur DMG ko eject kar dein (Finder sidebar mein ⏏).

> ⚠️ **App ko DMG window ke andar se mat kholein.** Hamesha **Applications** folder se kholein, warna updates install nahi honge ("Update error").
> *(Never run the app from inside the DMG window. Always open it from Applications, otherwise updates can't install.)*

## 2. Pehli dafa kholna (sirf ek baar, only the first time)

Yeh app Apple App Store se nahi hai, is liye macOS pehli dafa warning dikhata hai. Yeh normal hai, aur sirf ek baar karna padta hai.
*(The app isn't from the App Store, so macOS warns you the first time. This is expected and only happens once.)*

### macOS 15 (Sequoia) ya naya, macOS 26 samait (or newer, including macOS 26)

1. **Applications** mein **Pinnacle ERP** par double-click karein. Message aayega: *"Pinnacle ERP" Not Opened*. **Done** dabayein.
2. **System Settings → Privacy & Security** kholein.
3. Neeche scroll karein. Wahan likha hoga *"Pinnacle ERP" was blocked…*. **Open Anyway** dabayein.
4. Mac ka password / Touch ID dein, phir **Open** dabayein.

### macOS 14 (Sonoma) ya purana (or older)

1. **Applications** mein **Pinnacle ERP** par **right-click** (ya Control + click) karein, phir **Open**.
2. Warning mein dobara **Open** dabayein.

Iske baad app hamesha normal double-click se khulegi. *(After this, it opens normally.)*

### Agar "damaged" ya "can't be opened" likha aaye (if it says "damaged")

**Terminal** app kholein aur yeh command paste karke Enter dabayein:

```bash
xattr -cr "/Applications/Pinnacle ERP.app"
```

Phir app dobara kholein.

## Company Code (Mac aur Windows dono, sirf ek baar)

Pehli dafa app **Company Code** poochegi. Pinnacle Technology ka diya hua code daalein (jaise `cmccrm`) aur **Continue** dabayein.
App yeh code yaad rakhegi aur aage seedha aap ki company ka ERP kholegi.
*(On first launch, enter the company code Pinnacle Technology gave you, e.g. `cmccrm`. The app remembers it.)*

Company badalni ho to: menu **Pinnacle ERP → Switch Company…** (Windows par **File → Switch Company…**).

## 3. Updates

App khud updates check karti hai. Naya version aane par message aayega. **Install & Restart** dabayein, app update ho kar dobara khul jayegi. Kuch download ya install karne ki zaroorat nahi.
Manually check karne ke liye: menu **Pinnacle ERP → Check for Updates…**
*(The app checks for updates automatically on launch. Click "Install & Restart" when asked.)*

## Windows par install (Windows 10 / 11)

1. Release page se `Pinnacle.ERP_x.y.z_x64-setup.exe` download karein. *(Download the -setup.exe file.)*
2. File par double-click karein.
3. Agar blue screen aaye **"Windows protected your PC"**, to **More info** dabayein, phir **Run anyway**. Yeh sirf pehli dafa hota hai, kyunki app paid certificate se signed nahi hai.
4. Installer mein **Install** dabayein. Admin password ki zaroorat nahi.
5. Start Menu ya Desktop shortcut se **Pinnacle ERP** kholein.

Updates Windows par bhi khud aate hain: message aane par **Install & Restart** dabayein, installer chhoti si progress window dikha kar app dobara khol dega.

## 4. Masail (troubleshooting)

| Masla | Hal |
|---|---|
| "Can't reach Pinnacle ERP" | Internet check karein, phir **Try again** dabayein. |
| Page atak gaya / blank | **⌘R** (Reload), ya menu **View → Go to Home** (⇧⌘H). |
| "Company not found" | Code dobara check karein, ya Pinnacle Technology se sahi code lein. |
| Ghalat company khul gayi | Menu **Switch Company…** se sahi code daalein. |
| Download ki hui file | Reports/exports **Downloads** folder mein save hote hain, aur Finder khud khul jata hai. |

Madad ke liye Pinnacle Technology se rabta karein. *(For help, contact Pinnacle Technology.)*
