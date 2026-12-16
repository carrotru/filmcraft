## 下載

- **Windows**：`FilmCraft-Podcast-Windows.zip`
- **Mac（M1／M2／M3／M4 等 Apple 晶片）**：`FilmCraft-Podcast-Mac.zip`

下載後解壓縮就能用，不用安裝。

## 第一次開啟

這個版本沒有付費的開發者簽章，所以系統第一次會擋：

- **Windows**：出現「Windows 已保護您的電腦」時，按「其他資訊」→「仍要執行」。
- **Mac**：
  1. 把 App 拖到「應用程式」資料夾，雙擊開啟，出現「無法驗證開發者」時按「完成」。
  2. 打開「系統設定」→「隱私權與安全性」，往下捲，按「強制打開」（或「仍要打開」），輸入密碼。
  3. 之後就能正常開啟。
  如果顯示「已損毀」，打開「終端機」貼上下面這行，按 Enter 後再開一次：
  `xattr -cr /Applications/FilmCraft*.app`

## 關於教學版

介面和 Premiere 一樣，但只開放 Podcast 雙機／三機剪輯用得到的功能，其他選項會呈灰色。
開放哪些功能見 `podcast-teaching.md`；老師可以把 `podcast-allowlist.txt` 放在程式旁邊來調整。

本軟體修改自 [storytold/filmcraft](https://github.com/storytold/filmcraft)，依 MIT／Apache-2.0 授權使用。
