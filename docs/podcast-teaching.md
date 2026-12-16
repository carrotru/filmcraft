# FilmCraft Podcast 教學版

這個版本保留 FilmCraft 完整、跟 Premiere 相同的介面，但只開放雙機/三機 Podcast 剪輯用得到的功能。
其他選單項目仍然顯示在原本位置，只是呈灰色，點了、按快捷鍵都沒有反應，狀態列會顯示「Podcast 教學版：這個功能已關閉」。

## 怎麼調整開放的功能

1. 把 `crates/ui-egui/src/podcast-allowlist.txt` 複製一份，放在 FilmCraft 執行檔旁邊，檔名保持 `podcast-allowlist.txt`。
2. 在裡面加上或刪掉下表的 id（一行一個，結尾 `*` 代表同開頭的全部）。
3. 重新開啟 FilmCraft 即生效，不用重新編譯。

老師要暫時用完整版：啟動前設環境變數 `FILMCRAFT_FULL=1`。

不在選單上的操作（工具列的剃刀/選取工具、J/K/L 播放、多機檢視裡按數字鍵切鏡頭）不受限制。

## 全部選單項目


### File

| 開放 | 位置 | 項目 | id |
|---|---|---|---|
| ✅ | File > New | Project… | `file.newProject` |
| — | File > New | Demo Project | `file.openDemoProject` |
| ✅ | File > New | Sequence… | `file.newSequence` |
| ✅ | File > New | Sequence From Clip | `file.newSequenceFromClip` |
| ✅ | File > New | Bin | `file.newBin` |
| — | File > New | Bin From Selection | `file.newBinFromSelection` |
| — | File > New | Search Bin | `file.newSearchBin` |
| — | File > New | Offline File… | `file.newOfflineFile` |
| — | File > New | Adjustment Layer… | `file.newAdjustmentLayer` |
| — | File > New | Bars and Tone… | `file.newBarsAndTone` |
| — | File > New | Black Video… | `file.newBlackVideo` |
| — | File > New | Color Matte… | `file.newColorMatte` |
| — | File > New | Universal Counting Leader… | `file.newCountingLeader` |
| — | File > New | Transparent Video… | `file.newTransparentVideo` |
| — | File > Import From | Demo Footage | `file.importDemoFootage` |
| — | File > Export | EDL… | `file.exportEdl` |
| — | File > Export | Selection as FilmCraft Project… | `file.exportSelectionProject` |
| — | File > Export | Avid Log Exchange… | `file.exportAle` |
| — | File > Export | OpenTimelineIO… | `file.exportOtio` |
| — | File > Export | Final Cut Pro XML… | `file.exportFcp7Xml` |
| — | File > Export | FCPXML… | `file.exportFcpxml` |
| — | File > Export | AAF… | `file.exportAaf` |
| — | File > Export | OMF… | `file.exportOmf` |
| ✅ | File | Open Project… | `file.open` |
| ✅ | File > Open Recent | Clear Recent Files | `file.clearRecent` |
| ✅ | File | Close | `file.close` |
| ✅ | File | Close Project | `file.closeProject` |
| — | File | Close All Projects | `file.closeAllProjects` |
| — | File | Close All Other Projects | `file.closeAllOtherProjects` |
| ✅ | File | Save | `file.save` |
| ✅ | File | Save As… | `file.saveAs` |
| ✅ | File | Save a Copy… | `file.saveCopy` |
| — | File | Save as Template… | `file.saveAsTemplate` |
| — | File | Save All | `file.saveAll` |
| — | File | Revert | `file.revert` |
| — | File | Recover Unsaved Changes… | `file.recover` |
| ✅ | File > Export | Media… | `file.exportMedia` |

### Edit

| 開放 | 位置 | 項目 | id |
|---|---|---|---|
| ✅ | Edit | Undo | `edit.undo` |
| ✅ | Edit | Redo | `edit.redo` |
| ✅ | Edit | Cut | `edit.cut` |
| ✅ | Edit | Copy | `edit.copy` |
| ✅ | Edit | Paste | `edit.paste` |
| ✅ | Edit | Paste Insert | `edit.pasteInsert` |
| — | Edit | Paste Attributes… | `edit.pasteAttributes` |
| — | Edit | Remove Attributes… | `edit.removeAttributes` |
| ✅ | Edit | Clear | `edit.clear` |
| ✅ | Edit | Ripple Delete | `edit.rippleDelete` |
| — | Edit | Ripple Delete Head Frame | `edit.rippleDeleteHead` |
| ✅ | Edit | Select All | `edit.selectAll` |
| — | Edit | Select All Matching | `edit.selectAllMatching` |
| ✅ | Edit | Deselect All | `edit.deselectAll` |
| — | Edit | Find… | `edit.find` |
| — | Edit | Find Next | `edit.findNext` |
| — | Edit | Duplicate | `edit.duplicate` |
| — | Edit > Label | Select Label Group | `edit.selectLabelGroup` |
| — | Edit > Label | Violet | `edit.label.violet` |
| — | Edit > Label | Iris | `edit.label.iris` |
| — | Edit > Label | Caribbean | `edit.label.caribbean` |
| — | Edit > Label | Lavender | `edit.label.lavender` |
| — | Edit > Label | Cerulean | `edit.label.cerulean` |
| — | Edit > Label | Forest | `edit.label.forest` |
| — | Edit > Label | Rose | `edit.label.rose` |
| — | Edit > Label | Mango | `edit.label.mango` |
| — | Edit > Label | Purple | `edit.label.purple` |
| — | Edit > Label | Blue | `edit.label.blue` |
| — | Edit > Label | Teal | `edit.label.teal` |
| — | Edit > Label | Magenta | `edit.label.magenta` |
| — | Edit > Label | Tan | `edit.label.tan` |
| — | Edit > Label | Green | `edit.label.green` |
| — | Edit > Label | Brown | `edit.label.brown` |
| — | Edit > Label | Yellow | `edit.label.yellow` |
| — | Edit | Remove Unused | `edit.removeUnused` |
| — | Edit | Consolidate Duplicates | `edit.consolidateDuplicates` |
| — | Edit | Edit Original | `edit.editOriginal` |

### Clip

| 開放 | 位置 | 項目 | id |
|---|---|---|---|
| ✅ | Clip | Rename… | `clip.rename` |
| — | Clip | Make Subclip… | `clip.makeSubclip` |
| — | Clip | Edit Subclip… | `clip.editSubclip` |
| — | Clip | Edit Offline… | `clip.editOffline` |
| — | Clip | Source Settings… | `clip.sourceSettings` |
| — | Clip > Modify | Audio Channels… | `clip.audioChannels` |
| — | Clip > Modify | Interpret Footage… | `clip.interpretFootage` |
| — | Clip > Modify | Timecode… | `clip.modifyTimecode` |
| — | Clip > Video Options | Frame Hold Options… | `clip.frameHoldOptions` |
| — | Clip > Video Options | Add Frame Hold | `clip.frameHold` |
| — | Clip > Video Options | Insert Frame Hold Segment | `clip.insertFrameHoldSegment` |
| — | Clip > Video Options | Field Options… | `clip.fieldOptions` |
| — | Clip > Video Options > Time Interpolation | Frame Sampling | `clip.timeInterpolation.frameSampling` |
| — | Clip > Video Options > Time Interpolation | Frame Blending | `clip.timeInterpolation.frameBlending` |
| — | Clip > Video Options > Time Interpolation | Optical Flow | `clip.timeInterpolation.opticalFlow` |
| ✅ | Clip > Video Options | Scale to Frame Size | `clip.scaleToFrameSize` |
| — | Clip > Video Options | Fit to frame | `clip.fitToFrame` |
| ✅ | Clip > Video Options | Fill frame | `clip.fillFrame` |
| ✅ | Clip > Audio Options | Audio Gain… | `clip.audioGain` |
| — | Clip > Audio Options | Breakout to Mono | `clip.breakoutToMono` |
| — | Clip > Audio Options | Extract Audio | `clip.extractAudio` |
| — | Clip | Speed/Duration… | `clip.speedDuration` |
| — | Clip | Scene Edit Detection… | `clip.sceneEditDetection` |
| ✅ | Clip | Enable | `clip.enable` |
| ✅ | Clip | Link | `clip.link` |
| — | Clip | Group | `clip.group` |
| — | Clip | Ungroup | `clip.ungroup` |
| — | Clip | Nest… | `clip.nest` |

### Sequence

| 開放 | 位置 | 項目 | id |
|---|---|---|---|
| ✅ | Sequence | Sequence Settings… | `sequence.settings` |
| — | Sequence | Render Effects In to Out | `sequence.renderEffectsInToOut` |
| ✅ | Sequence | Render In to Out | `sequence.renderInToOut` |
| — | Sequence | Render Selection | `sequence.renderSelection` |
| — | Sequence | Render Audio | `sequence.renderAudio` |
| ✅ | Sequence | Delete Render Files | `sequence.deleteRenderFiles` |
| — | Sequence | Delete Render Files In to Out | `sequence.deleteRenderFilesInToOut` |
| — | Sequence | Match Frame | `sequence.matchFrame` |
| — | Sequence | Reverse Match Frame | `sequence.reverseMatchFrame` |
| ✅ | Sequence | Add Edit | `sequence.addEdit` |
| ✅ | Sequence | Add Edit to All Tracks | `sequence.addEditAllTracks` |
| — | Sequence | Trim Edit | `trim.edit` |
| — | Sequence | Apply Video Transition | `sequence.applyVideoTransition` |
| ✅ | Sequence | Apply Audio Transition | `sequence.applyAudioTransition` |
| — | Sequence | Apply Default Transitions to Selection | `trim.applyDefaultTransition` |
| ✅ | Sequence | Lift | `sequence.lift` |
| ✅ | Sequence | Extract | `sequence.extract` |
| ✅ | Sequence | Close Gap | `sequence.closeGap` |
| ✅ | Sequence > Go to Gap | Next in Sequence | `sequence.goToNextGap` |
| ✅ | Sequence > Go to Gap | Previous in Sequence | `sequence.goToPrevGap` |
| — | Sequence > Go to Gap | Next in Track | `sequence.goToNextGapInTrack` |
| — | Sequence > Go to Gap | Previous in Track | `sequence.goToPrevGapInTrack` |
| ✅ | Sequence | Snap in Timeline | `sequence.snap` |
| ✅ | Sequence | Linked Selection | `sequence.linkedSelection` |
| — | Sequence | Selection Follows Playhead | `sequence.selectionFollowsPlayhead` |
| — | Sequence | Show Through Edits | `sequence.showThroughEdits` |
| — | Sequence | Normalize Mix Track… | `sequence.normalizeMixTrack` |
| — | Sequence | Make Subsequence | `sequence.makeSubsequence` |
| — | Sequence | Transcribe Sequence… | `sequence.transcribe` |
| — | Sequence | Simplify Sequence… | `sequence.simplify` |
| ✅ | Sequence | Add Tracks… | `sequence.addTracks` |
| ✅ | Sequence | Delete Tracks… | `sequence.deleteTracks` |
| — | Sequence | Color Management… | `sequence.colorSettings` |
| — | Sequence | Add Audio Submix Track | `mixer.addSubmix` |

### Markers

| 開放 | 位置 | 項目 | id |
|---|---|---|---|
| ✅ | Markers | Mark In | `markers.markIn` |
| ✅ | Markers | Mark Out | `markers.markOut` |
| ✅ | Markers | Mark Clip | `markers.markClip` |
| — | Markers | Mark Selection | `markers.markSelection` |
| — | Markers > Mark Split | Video In | `markers.markSplitVideoIn` |
| — | Markers > Mark Split | Video Out | `markers.markSplitVideoOut` |
| — | Markers > Mark Split | Audio In | `markers.markSplitAudioIn` |
| — | Markers > Mark Split | Audio Out | `markers.markSplitAudioOut` |
| ✅ | Markers | Go to In | `markers.goToIn` |
| ✅ | Markers | Go to Out | `markers.goToOut` |
| — | Markers > Go to Split | Video In | `markers.goToSplitVideoIn` |
| — | Markers > Go to Split | Video Out | `markers.goToSplitVideoOut` |
| — | Markers > Go to Split | Audio In | `markers.goToSplitAudioIn` |
| — | Markers > Go to Split | Audio Out | `markers.goToSplitAudioOut` |
| ✅ | Markers | Clear In | `markers.clearIn` |
| ✅ | Markers | Clear Out | `markers.clearOut` |
| ✅ | Markers | Clear In and Out | `markers.clearInOut` |
| ✅ | Markers | Add Marker | `markers.add` |
| — | Markers | Add Range Marker | `markers.addRange` |
| — | Markers | Add Range Marker to In and Out | `markers.addRangeInOut` |
| ✅ | Markers | Go to Next Marker | `markers.goNext` |
| ✅ | Markers | Go to Previous Marker | `markers.goPrev` |
| ✅ | Markers | Clear Selected Marker | `markers.clearCurrent` |
| — | Markers | Export Markers as CSV… | `markers.exportCsv` |
| ✅ | Markers | Clear Markers | `markers.clearAll` |
| — | Markers | Show All Marker Colors | `markers.showAllMarkerColors` |
| — | Markers | Add Chapter Marker… | `markers.addChapter` |
| — | Markers | Add Flash Cue Marker… | `markers.addFlashCue` |
| — | Markers | Ripple Sequence Markers | `markers.rippleSequenceMarkers` |
| — | Markers | Copy Paste Includes Sequence Markers | `markers.copyPasteIncludesSequenceMarkers` |

### Clip

| 開放 | 位置 | 項目 | id |
|---|---|---|---|
| ✅ | Clip | Insert | `source.insert` |
| ✅ | Clip | Overwrite | `source.overwrite` |
| — | Clip > Replace With Clip | From Source Monitor | `clip.replaceFromSource` |
| — | Clip > Replace With Clip | From Source Monitor, Match Frame | `clip.replaceFromSourceMatchFrame` |
| — | Clip > Replace With Clip | From Bin | `clip.replaceFromBin` |
| — | Clip | Restore Captions from Source Clip | `clip.restoreCaptionsFromSource` |
| — | Clip | Update Metadata… | `clip.updateMetadata` |
| — | Clip | Generate Audio Waveform | `clip.generateAudioWaveform` |
| — | Clip | Automate to Sequence… | `clip.automateToSequence` |

### Sequence

| 開放 | 位置 | 項目 | id |
|---|---|---|---|
| — | Sequence > Captions | Add New Caption Track… | `captions.newTrack` |
| — | Sequence > Captions | Add Caption at Playhead | `captions.add` |
| — | Sequence > Captions | Go to Next Caption Segment | `captions.next` |
| — | Sequence > Captions | Go to Previous Caption Segment | `captions.previous` |
| — | Sequence > Captions | Show All Caption Tracks | `captions.showAll` |
| — | Sequence > Captions | Show Active Caption Tracks Only | `captions.showActiveOnly` |
| — | Sequence > Captions | Hide All Caption Tracks | `captions.hideAll` |

### File

| 開放 | 位置 | 項目 | id |
|---|---|---|---|
| — | File > Export | Captions… | `captions.export` |

### Clip

| 開放 | 位置 | 項目 | id |
|---|---|---|---|
| ✅ | Clip | Synchronize… | `clip.synchronize` |
| — | Clip | Merge Clips… | `clip.mergeClips` |
| ✅ | Clip | Create Multi-Camera Source Sequence… | `clip.createMulticam` |
| ✅ | Clip > Multi-Camera | Enable | `clip.multicamEnable` |
| ✅ | Clip > Multi-Camera | Flatten | `clip.multicamFlatten` |

### Graphics

| 開放 | 位置 | 項目 | id |
|---|---|---|---|
| ✅ | Graphics > New Layer | Text | `graphics.newText` |
| — | Graphics > New Layer | Vertical Text | `graphics.newVerticalText` |
| — | Graphics > New Layer | Rectangle | `graphics.newRectangle` |
| — | Graphics > New Layer | Ellipse | `graphics.newEllipse` |
| — | Graphics > New Layer | Polygon | `graphics.newPolygon` |
| — | Graphics > New Layer | From file… | `graphics.newFromFile` |
| — | Graphics > Align to Video Frame | Left | `graphics.alignFrame.left` |
| — | Graphics > Align to Video Frame | Center Horizontally | `graphics.alignFrame.hcenter` |
| — | Graphics > Align to Video Frame | Right | `graphics.alignFrame.right` |
| — | Graphics > Align to Video Frame | Top | `graphics.alignFrame.top` |
| — | Graphics > Align to Video Frame | Center Vertically | `graphics.alignFrame.vcenter` |
| — | Graphics > Align to Video Frame | Bottom | `graphics.alignFrame.bottom` |
| — | Graphics > Align to Video Frame as Group | Left | `graphics.alignGroup.left` |
| — | Graphics > Align to Video Frame as Group | Center Horizontally | `graphics.alignGroup.hcenter` |
| — | Graphics > Align to Video Frame as Group | Right | `graphics.alignGroup.right` |
| — | Graphics > Align to Video Frame as Group | Top | `graphics.alignGroup.top` |
| — | Graphics > Align to Video Frame as Group | Center Vertically | `graphics.alignGroup.vcenter` |
| — | Graphics > Align to Video Frame as Group | Bottom | `graphics.alignGroup.bottom` |
| — | Graphics > Align to Selection | Left | `graphics.alignSelection.left` |
| — | Graphics > Align to Selection | Center Horizontally | `graphics.alignSelection.hcenter` |
| — | Graphics > Align to Selection | Right | `graphics.alignSelection.right` |
| — | Graphics > Align to Selection | Top | `graphics.alignSelection.top` |
| — | Graphics > Align to Selection | Center Vertically | `graphics.alignSelection.vcenter` |
| — | Graphics > Align to Selection | Bottom | `graphics.alignSelection.bottom` |
| — | Graphics > Distribute | Distribute Vertically | `graphics.distributeVertically` |
| — | Graphics > Distribute | Distribute Space Vertically | `graphics.distributeSpaceVertically` |
| — | Graphics > Distribute | Distribute Horizontally | `graphics.distributeHorizontally` |
| — | Graphics > Distribute | Distribute Space Horizontally | `graphics.distributeSpaceHorizontally` |
| — | Graphics > Arrange | Bring to Front | `graphics.bringToFront` |
| — | Graphics > Arrange | Bring Forward | `graphics.bringForward` |
| — | Graphics > Arrange | Send Backward | `graphics.sendBackward` |
| — | Graphics > Arrange | Send to Back | `graphics.sendToBack` |
| — | Graphics > Select | Select Next Graphic | `graphics.selectNextGraphic` |
| — | Graphics > Select | Select Previous Graphic | `graphics.selectPreviousGraphic` |
| — | Graphics > Select | Select Next Layer | `graphics.selectNextLayer` |
| — | Graphics > Select | Select Previous Layer | `graphics.selectPreviousLayer` |
| — | Graphics | Reset All Parameters | `graphics.resetAllParameters` |
| — | Graphics | Reset Duration | `graphics.resetDuration` |
| — | Graphics | Export As Motion Graphics Template… | `graphics.template.export` |

### File

| 開放 | 位置 | 項目 | id |
|---|---|---|---|
| — | File > Export | Motion Graphics Template… | `file.exportGraphicsTemplate` |

### Graphics

| 開放 | 位置 | 項目 | id |
|---|---|---|---|
| — | Graphics | Install Motion Graphics Template… | `graphics.template.install` |
| — | Graphics | Upgrade Caption to Graphic | `graphics.upgradeCaption` |
| — | Graphics | Upgrade to Source Graphic | `graphics.upgradeToSourceGraphic` |
| — | Graphics | Replace Fonts in Projects… | `file.replaceFonts` |

### File

| 開放 | 位置 | 項目 | id |
|---|---|---|---|
| ✅ | File | Link Media… | `media.linkMedia` |
| — | File | Make Offline… | `media.makeOffline` |
| — | File | Import from Media Browser | `file.importFromMediaBrowser` |
| ✅ | File | Import… | `file.import` |
| — | File | Import Image Sequence… | `file.importImageSequence` |

### Clip

| 開放 | 位置 | 項目 | id |
|---|---|---|---|
| — | Clip > Proxy | Create Proxies… | `media.createProxies` |
| — | Clip > Proxy | Attach Proxies… | `media.attachProxies` |
| — | Clip > Proxy | Detach Proxies | `media.detachProxies` |
| — | Clip > Proxy | Reconnect Full Resolution Media… | `media.reconnectFullRes` |

### View

| 開放 | 位置 | 項目 | id |
|---|---|---|---|
| — | View | Toggle Proxies | `media.toggleProxies` |

### File

| 開放 | 位置 | 項目 | id |
|---|---|---|---|
| — | File > Get Media File Properties for | File… | `file.mediaPropertiesFile` |
| — | File > Get Media File Properties for | Selection… | `file.mediaProperties` |
| — | File > Project Settings | General… | `file.projectSettings.general` |
| — | File > Project Settings | Scratch Disks… | `file.projectSettings.scratchDisks` |
| — | File > Project Settings | Ingest Settings… | `project.ingestSettings` |
| — | File | Project Manager… | `file.projectManager` |

### Sequence

| 開放 | 位置 | 項目 | id |
|---|---|---|---|
| — | Sequence > Transcript | Transcribe… | `transcript.generate` |
| — | Sequence > Transcript | Delete Transcript | `transcript.delete` |
| — | Sequence > Transcript | Remove Pauses | `transcript.removePauses` |
| — | Sequence > Transcript | Remove Filler Words | `transcript.removeFillers` |
| — | Sequence > Transcript | Create Captions from Transcript… | `transcript.createCaptions` |

### Clip

| 開放 | 位置 | 項目 | id |
|---|---|---|---|
| — | Clip > Remix | Enable Remix | `clip.remix.enable` |
| — | Clip > Remix | Remix Properties… | `clip.remix.properties` |
| — | Clip > Remix | Revert Remix | `clip.remix.revert` |

### Edit

| 開放 | 位置 | 項目 | id |
|---|---|---|---|
| ✅ | Edit > Language | English | `app.language.english` |
| ✅ | Edit > Language | Bahasa Indonesia | `app.language.indonesian` |
| ✅ | Edit > Language | Bosanski | `app.language.bosnian` |
| ✅ | Edit > Language | Čeština | `app.language.czech` |
| ✅ | Edit > Language | Deutsch | `app.language.german` |
| ✅ | Edit > Language | Español | `app.language.spanish` |
| ✅ | Edit > Language | Français | `app.language.french` |
| ✅ | Edit > Language | Italiano | `app.language.italian` |
| ✅ | Edit > Language | Polski | `app.language.polish` |
| ✅ | Edit > Language | Português (Brasil) | `app.language.portuguese` |
| ✅ | Edit > Language | Svenska | `app.language.swedish` |
| ✅ | Edit > Language | Türkçe | `app.language.turkish` |
| ✅ | Edit > Language | Русский | `app.language.russian` |
| ✅ | Edit > Language | Українська | `app.language.ukrainian` |
| ✅ | Edit > Language | 日本語 | `app.language.japanese` |
| ✅ | Edit > Language | 简体中文 | `app.language.chinese` |
| ✅ | Edit > Language | 한국어 | `app.language.korean` |

### View

| 開放 | 位置 | 項目 | id |
|---|---|---|---|
| ✅ | View | Zoom In | `view.zoomIn` |
| ✅ | View | Zoom Out | `view.zoomOut` |
| ✅ | View | Zoom to Sequence | `view.zoomToSequence` |
| ✅ | View | Reset Interface Zoom | `view.resetInterfaceZoom` |
| ✅ | View > Playback Resolution | Full | `view.playbackRes.full` |
| ✅ | View > Playback Resolution | 1/2 | `view.playbackRes.half` |
| ✅ | View > Playback Resolution | 1/4 | `view.playbackRes.quarter` |
| ✅ | View > Playback Resolution | 1/8 | `view.playbackRes.eighth` |
| ✅ | View > Playback Resolution | 1/16 | `view.playbackRes.sixteenth` |
| ✅ | View > Paused Resolution | Full | `view.pausedRes.full` |
| ✅ | View > Paused Resolution | 1/2 | `view.pausedRes.half` |
| ✅ | View > Paused Resolution | 1/4 | `view.pausedRes.quarter` |
| ✅ | View > Paused Resolution | 1/8 | `view.pausedRes.eighth` |
| ✅ | View > Paused Resolution | 1/16 | `view.pausedRes.sixteenth` |
| — | View | High Quality Playback | `view.highQualityPlayback` |
| ✅ | View > Display Mode | Composite Video | `view.display.composite` |
| — | View > Display Mode | Alpha | `view.display.alpha` |
| — | View > Display Mode | Red | `view.display.red` |
| — | View > Display Mode | Green | `view.display.green` |
| — | View > Display Mode | Blue | `view.display.blue` |
| ✅ | View > Display Mode | Multi-Camera | `view.display.multicam` |
| — | View > Display Mode | Audio Waveform | `view.display.audioWaveform` |
| — | View > Display Mode | Comparison View | `view.display.comparison` |
| — | View > Display Mode | Video and Audio Waveform Split | `view.display.videoAndWaveform` |
| ✅ | View > Magnification | Fit | `view.magnification.fit` |
| — | View > Magnification | 10% | `view.magnification.10` |
| — | View > Magnification | 25% | `view.magnification.25` |
| — | View > Magnification | 50% | `view.magnification.50` |
| — | View > Magnification | 75% | `view.magnification.75` |
| — | View > Magnification | 100% | `view.magnification.100` |
| — | View > Magnification | 150% | `view.magnification.150` |
| — | View > Magnification | 200% | `view.magnification.200` |
| — | View > Magnification | 400% | `view.magnification.400` |
| — | View > Magnification | 800% | `view.magnification.800` |
| — | View > Magnification | 1600% | `view.magnification.1600` |
| — | View | Show Rulers | `view.showRulers` |
| — | View | Show Guides | `view.showGuides` |
| — | View | Lock Guides | `view.lockGuides` |
| — | View | Add Guide… | `view.addGuide` |
| — | View | Clear Guides | `view.clearGuides` |
| — | View | Snap in Program Monitor | `view.snapInProgramMonitor` |
| — | View > Guide Templates | Safe Margins | `view.safeMargins` |
| — | View > Guide Templates | Save Guides as Template… | `view.guideTemplates.save` |
| — | View > Guide Templates | Manage Guides… | `view.guideTemplates.manage` |
| — | View | Dynamic Audio Waveforms | `view.dynamicAudioWaveforms` |
| ✅ | View | Multi-Camera View | `multicam.toggleView` |
| ✅ | View > Appearance | Darkest | `view.theme.dark` |
| ✅ | View > Appearance | Dark | `view.theme.medium` |
| ✅ | View > Appearance | Light | `view.theme.light` |
| — | View > Appearance | Next Appearance Mode | `view.appearanceMode.next` |

### Window

| 開放 | 位置 | 項目 | id |
|---|---|---|---|
| — | Window > Workspaces | All Panels | `window.workspace.allpanels` |
| — | Window > Workspaces | Assembly | `window.workspace.assembly` |
| ✅ | Window > Workspaces | Audio | `window.workspace.audio` |
| — | Window > Workspaces | Captions and Graphics | `window.workspace.captionsandgraphics` |
| — | Window > Workspaces | Color | `window.workspace.color` |
| ✅ | Window > Workspaces | Editing | `window.workspace.editing` |
| — | Window > Workspaces | Effects | `window.workspace.effects` |
| — | Window > Workspaces | Learning | `window.workspace.learning` |
| — | Window > Workspaces | Lined Script | `window.workspace.script` |
| — | Window > Workspaces | Review | `window.workspace.review` |
| — | Window > Workspaces | Vertical | `window.workspace.vertical` |
| ✅ | Window > Workspaces | Reset to Saved Layout | `window.workspace.reset` |
| — | Window > Workspaces | Save Changes to this Workspace | `window.workspace.saveChanges` |
| — | Window > Workspaces | Save as New Workspace… | `window.workspace.saveAs` |
| — | Window > Workspaces | Edit Workspaces… | `window.workspace.edit` |

### File

| 開放 | 位置 | 項目 | id |
|---|---|---|---|
| ✅ | File > Export | Export | `mode.export` |

### Help

| 開放 | 位置 | 項目 | id |
|---|---|---|---|
| — | Help | Join the ArtCraft Discord… | `help.discord` |
| — | Help | ArtCraft Website | `help.website` |
| — | Help | FilmCraft on getartcraft.com | `help.appPage` |
| — | Help | FilmCraft on GitHub | `help.github` |
| — | Help | Report an Issue… | `help.reportIssue` |
| — | Help | Reveal Log Files… | `help.revealLogFiles` |
| — | Help | System Compatibility Report… | `help.systemCompatibilityReport` |
| — | Help | Check for Updates… | `app.checkForUpdates` |
| ✅ | Help | About FilmCraft | `app.about` |

### Edit

| 開放 | 位置 | 項目 | id |
|---|---|---|---|
| — | Edit | Keyboard Shortcuts… | `app.keyboardShortcuts` |
| — | Edit > Preferences | General… | `app.settings.general` |
| — | Edit > Preferences | Appearance… | `app.settings.appearance` |
| — | Edit > Preferences | Audio… | `app.settings.audio` |
| ✅ | Edit > Preferences | Audio Hardware… | `app.settings.audioHardware` |
| ✅ | Edit > Preferences | Auto Save… | `app.settings.autoSave` |
| — | Edit > Preferences | Color… | `app.settings.color` |
| — | Edit > Preferences | Graphics… | `app.settings.graphics` |
| — | Edit > Preferences | Labels… | `app.settings.labels` |
| — | Edit > Preferences | Media… | `app.settings.media` |
| — | Edit > Preferences | Media Analysis & Transcription… | `app.settings.mediaAnalysis` |
| — | Edit > Preferences | Media Cache… | `app.settings.mediaCache` |
| — | Edit > Preferences | Memory… | `app.settings.memory` |
| — | Edit > Preferences | Playback… | `app.settings.playback` |
| — | Edit > Preferences | Plugins… | `app.settings.plugins` |
| — | Edit > Preferences | Timeline… | `app.settings.timeline` |
| — | Edit > Preferences | Trim… | `app.settings.trim` |

### Window

| 開放 | 位置 | 項目 | id |
|---|---|---|---|
| — | Window | New Project Panel | `projectPanel.newPanel` |

### Help

| 開放 | 位置 | 項目 | id |
|---|---|---|---|
| — | Help | FilmCraft Help… | `help.filmcraftHelp` |

### Window

| 開放 | 位置 | 項目 | id |
|---|---|---|---|
| ✅ | Window | Project | `window.panel.Project` |
| — | Window | Media Browser | `window.panel.MediaBrowser` |
| — | Window | Libraries | `window.panel.Libraries` |
| — | Window | Info | `window.panel.Info` |
| — | Window | Effects | `window.panel.Effects` |
| ✅ | Window | Markers | `window.panel.Markers` |
| ✅ | Window | History | `window.panel.History` |
| ✅ | Window | Source | `window.panel.Source` |
| ✅ | Window | Effect Controls | `window.panel.EffectControls` |
| ✅ | Window | Audio Clip Mixer | `window.panel.AudioClipMixer` |
| — | Window | Metadata | `window.panel.Metadata` |
| ✅ | Window | Program | `window.panel.Program` |
| ✅ | Window | Timeline | `window.panel.Timeline` |
| ✅ | Window | Tools | `window.panel.Tools` |
| ✅ | Window | Audio Meters | `window.panel.AudioMeters` |
| — | Window | Audio Track Mixer | `window.panel.AudioTrackMixer` |
| — | Window | Color Grading | `window.panel.LumetriColor` |
| — | Window | Video Scopes | `window.panel.LumetriScopes` |
| — | Window | Essential Graphics | `window.panel.EssentialGraphics` |
| — | Window | Essential Sound | `window.panel.EssentialSound` |
| — | Window | Text to Speech | `window.panel.TextToSpeech` |
| — | Window | Properties | `window.panel.Properties` |
| — | Window | Text | `window.panel.Text` |
| — | Window | Lined Script | `window.panel.Script` |
| — | Window | Events | `window.panel.Events` |
| — | Window | Progress | `window.panel.Progress` |
| — | Window | Reference Monitor | `window.panel.ReferenceMonitor` |
| — | Window | Timecode | `window.panel.Timecode` |
| — | Window | Project Notes | `window.panel.ProjectNotes` |
