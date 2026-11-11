//! The `Core` accessors that read and write one option of `options.ini` as it is (spec/ui/options.md, table of section B, column "Lua accessors on
//! `Core`"): the name of each getter and setter and the key it reaches. The accessors that do more than that (derived values, colours, one slot
//! of a list, the display) are in `option_special_members.rs`.

/// The accessors of one option.
pub struct Accessors {
	/// The key in `options.ini`.
	pub key: &'static str,
	/// The names that read it, in the order of the class table.
	pub getters: &'static [&'static str],
	/// The names that write it.
	pub setters: &'static [&'static str],
}

/// The accessors named in the spec's table, one row per option.
pub const PLAIN_ACCESSORS: &[Accessors] = &[
	Accessors {
		key: "3DGroundItem",
		getters: &["isOption3DGroundItem"],
		setters: &["setOption3DGroundItem"],
	},
	Accessors {
		key: "actionProgressBarSize",
		getters: &["getOptionActionProgressBarSize"],
		setters: &["setOptionActionProgressBarSize"],
	},
	Accessors {
		key: "aimTextureIndex",
		getters: &["getOptionAimTextureIndex"],
		setters: &["setOptionAimTextureIndex"],
	},
	Accessors {
		key: "ambientVolume",
		getters: &["getOptionAmbientVolume"],
		setters: &["setOptionAmbientVolume"],
	},
	Accessors {
		key: "autoDrink",
		getters: &["getOptionAutoDrink"],
		setters: &["setOptionAutoDrink"],
	},
	Accessors {
		key: "autoProneAtk",
		getters: &["isOptionAutoProneAtk"],
		setters: &["setOptionAutoProneAtk"],
	},
	Accessors {
		key: "autoRevealPrintMediaMapLocations",
		getters: &["getOptionAutoRevealPrintMediaMapLocations"],
		setters: &["setOptionAutoRevealPrintMediaMapLocations"],
	},
	Accessors {
		key: "autoWalkContainer",
		getters: &["getOptionAutoWalkContainer"],
		setters: &["setOptionAutoWalkContainer"],
	},
	Accessors {
		key: "bloodDecals",
		getters: &["getOptionBloodDecals"],
		setters: &["setOptionBloodDecals"],
	},
	Accessors {
		key: "borderless",
		getters: &["getOptionBorderlessWindow"],
		setters: &["setOptionBorderlessWindow"],
	},
	Accessors {
		key: "bPerfReflections",
		getters: &["getPerfReflections"],
		setters: &["setPerfReflections"],
	},
	Accessors {
		key: "celsius",
		getters: &["isCelsius"],
		setters: &["setCelsius"],
	},
	Accessors {
		key: "chatFadeTime",
		getters: &["getOptionChatFadeTime"],
		setters: &["setOptionChatFadeTime"],
	},
	Accessors {
		key: "chatFontSize",
		getters: &["getOptionChatFontSize"],
		setters: &["setOptionChatFontSize"],
	},
	Accessors {
		key: "chatOpaqueOnFocus",
		getters: &["getOptionChatOpaqueOnFocus"],
		setters: &["setOptionChatOpaqueOnFocus"],
	},
	Accessors {
		key: "clock24Hour",
		getters: &["getOptionClock24Hour"],
		setters: &["setOptionClock24Hour"],
	},
	Accessors {
		key: "clockFormat",
		getters: &["getOptionClockFormat"],
		setters: &["setOptionClockFormat"],
	},
	Accessors {
		key: "clockSize",
		getters: &["getOptionClockSize"],
		setters: &["setOptionClockSize"],
	},
	Accessors {
		key: "codeFontSize",
		getters: &["getOptionCodeFontSize"],
		setters: &["setOptionCodeFontSize"],
	},
	Accessors {
		key: "colorblindPatterns",
		getters: &["getOptionColorblindPatterns"],
		setters: &["setOptionColorblindPatterns"],
	},
	Accessors {
		key: "contentTranslationsEnabled",
		getters: &["getContentTranslationsEnabled"],
		setters: &["setContentTranslationsEnabled"],
	},
	Accessors {
		key: "contextMenuFont",
		getters: &["getOptionContextMenuFont"],
		setters: &["setOptionContextMenuFont"],
	},
	Accessors {
		key: "controllerButtonStyle",
		getters: &["getOptionControllerButtonStyle"],
		setters: &["setOptionControllerButtonStyle"],
	},
	Accessors {
		key: "corpseShadows",
		getters: &["getOptionCorpseShadows"],
		setters: &["setOptionCorpseShadows"],
	},
	Accessors {
		key: "crosshairTextureIndex",
		getters: &["getOptionCrosshairTextureIndex"],
		setters: &["setOptionCrosshairTextureIndex"],
	},
	Accessors {
		key: "cycleContainerKey",
		getters: &["getOptionCycleContainerKey"],
		setters: &["setOptionCycleContainerKey"],
	},
	Accessors {
		key: "dblTapJogToSprint",
		getters: &["isOptiondblTapJogToSprint"],
		setters: &["setOptiondblTapJogToSprint"],
	},
	Accessors {
		key: "disableLightningDuringStorms",
		getters: &["getOptionDisableLightningDuringStorms"],
		setters: &["setOptionDisableLightningDuringStorms"],
	},
	Accessors {
		key: "doContainerOutline",
		getters: &["getOptionDoContainerOutline"],
		setters: &["setOptionDoContainerOutline"],
	},
	Accessors {
		key: "doDoorSpriteEffects",
		getters: &["getOptionDoDoorSpriteEffects"],
		setters: &["setOptionDoDoorSpriteEffects"],
	},
	Accessors {
		key: "doVideoEffects",
		getters: &["getOptionDoVideoEffects"],
		setters: &["setOptionDoVideoEffects"],
	},
	Accessors {
		key: "doWindSpriteEffects",
		getters: &["getOptionDoWindSpriteEffects"],
		setters: &["setOptionDoWindSpriteEffects"],
	},
	Accessors {
		key: "dropItemsOnSquareCenter",
		getters: &["getOptionDropItemsOnSquareCenter"],
		setters: &["setOptionDropItemsOnSquareCenter"],
	},
	Accessors {
		key: "enableDyslexicFont",
		getters: &["getOptionEnableDyslexicFont"],
		setters: &["setOptionEnableDyslexicFont"],
	},
	Accessors {
		key: "enableLeftJoystickRadialMenu",
		getters: &["getOptionEnableLeftJoystickRadialMenu"],
		setters: &["setOptionEnableLeftJoystickRadialMenu"],
	},
	Accessors {
		key: "focusloss",
		getters: &["getOptionPauseOnFocusloss"],
		setters: &["setOptionPauseOnFocusloss"],
	},
	Accessors {
		key: "fontSize",
		getters: &["getOptionFontSize"],
		setters: &["setOptionFontSize"],
	},
	Accessors {
		key: "fullScreen",
		getters: &["isFullScreen"],
		setters: &[],
	},
	Accessors {
		key: "gamepadBindingPreset",
		getters: &["getOptionGamepadBindingPreset"],
		setters: &["setOptionGamepadBindingPreset"],
	},
	Accessors {
		key: "gotNewBelt",
		getters: &[],
		setters: &["setGotNewBelt"],
	},
	Accessors {
		key: "highResPlacedItems",
		getters: &["getOptionHighResPlacedItems"],
		setters: &["setOptionHighResPlacedItems"],
	},
	Accessors {
		key: "ignoreProneZombieRange",
		getters: &["getOptionIgnoreProneZombieRange"],
		setters: &["setOptionIgnoreProneZombieRange"],
	},
	Accessors {
		key: "inventoryContainerSize",
		getters: &["getOptionInventoryContainerSize"],
		setters: &["setOptionInventoryContainerSize"],
	},
	Accessors {
		key: "inventoryFont",
		getters: &["getOptionInventoryFont"],
		setters: &["setOptionInventoryFont"],
	},
	Accessors {
		key: "iso_cursor",
		getters: &["getIsoCursorVisibility"],
		setters: &["setIsoCursorVisibility"],
	},
	Accessors {
		key: "jumpScareVolume",
		getters: &["getOptionJumpScareVolume"],
		setters: &["setOptionJumpScareVolume"],
	},
	Accessors {
		key: "language",
		getters: &["getOptionLanguageName"],
		setters: &["setOptionLanguageName"],
	},
	Accessors {
		key: "leaveKeyInIgnition",
		getters: &["getOptionLeaveKeyInIgnition"],
		setters: &["setOptionLeaveKeyInIgnition"],
	},
	Accessors {
		key: "lockCursorToWindow",
		getters: &["getOptionLockCursorToWindow"],
		setters: &["setOptionLockCursorToWindow"],
	},
	Accessors {
		key: "macosIgnoreMouseWheelAcceleration",
		getters: &["getOptionMacOSIgnoreMouseWheelAcceleration"],
		setters: &["setOptionMacOSIgnoreMouseWheelAcceleration"],
	},
	Accessors {
		key: "macosMapHorizontalMouseWheelToVertical",
		getters: &["getOptionMacOSMapHorizontalMouseWheelToVertical"],
		setters: &["setOptionMacOSMapHorizontalMouseWheelToVertical"],
	},
	Accessors {
		key: "mapViewPause",
		getters: &["getOptionMapViewPause"],
		setters: &["setOptionMapViewPause"],
	},
	Accessors {
		key: "maxActiveRagdolls",
		getters: &["getMaxActiveRagdolls"],
		setters: &["setMaxActiveRagdolls"],
	},
	Accessors {
		key: "maxChatOpaque",
		getters: &["getOptionMaxChatOpaque"],
		setters: &["setOptionMaxChatOpaque"],
	},
	Accessors {
		key: "maxCrosshairOffset",
		getters: &["getOptionMaxCrosshairOffset"],
		setters: &["setOptionMaxCrosshairOffset"],
	},
	Accessors {
		key: "maxTextureSize",
		getters: &["getMaxTextureSize", "getOptionMaxTextureSize"],
		setters: &["setOptionMaxTextureSize"],
	},
	Accessors {
		key: "maxVehicleTextureSize",
		getters: &["getMaxVehicleTextureSize", "getOptionMaxVehicleTextureSize"],
		setters: &["setOptionMaxVehicleTextureSize"],
	},
	Accessors {
		key: "measurementsFormat",
		getters: &["getOptionMeasurementFormat"],
		setters: &["setOptionMeasurementFormat"],
	},
	Accessors {
		key: "meleeOutline",
		getters: &["getOptionMeleeOutline"],
		setters: &["setOptionMeleeOutline"],
	},
	Accessors {
		key: "minChatOpaque",
		getters: &["getOptionMinChatOpaque"],
		setters: &["setOptionMinChatOpaque"],
	},
	Accessors {
		key: "modelTextureMipmaps",
		getters: &["getOptionModelTextureMipmaps"],
		setters: &["setOptionModelTextureMipmaps"],
	},
	Accessors {
		key: "moodleSize",
		getters: &["getOptionMoodleSize"],
		setters: &["setOptionMoodleSize"],
	},
	Accessors {
		key: "musicActionStyle",
		getters: &["getOptionMusicActionStyle"],
		setters: &["setOptionMusicActionStyle"],
	},
	Accessors {
		key: "musicLibrary",
		getters: &["getOptionMusicLibrary"],
		setters: &["setOptionMusicLibrary"],
	},
	Accessors {
		key: "musicVolume",
		getters: &["getOptionMusicVolume"],
		setters: &["setOptionMusicVolume"],
	},
	Accessors {
		key: "panCameraWhileAiming",
		getters: &["getOptionPanCameraWhileAiming"],
		setters: &["setOptionPanCameraWhileAiming"],
	},
	Accessors {
		key: "panCameraWhileDriving",
		getters: &["getOptionPanCameraWhileDriving"],
		setters: &["setOptionPanCameraWhileDriving"],
	},
	Accessors {
		key: "perfPuddles",
		getters: &["getPerfPuddles"],
		setters: &["setPerfPuddles"],
	},
	Accessors {
		key: "perfSkybox",
		getters: &["getPerfSkybox"],
		setters: &["setPerfSkybox"],
	},
	Accessors {
		key: "populateServerListOnStart",
		getters: &["isPopulateServerListOnStart"],
		setters: &["setPopulateServerListOnStart"],
	},
	Accessors {
		key: "precipitationSpeedMultiplier",
		getters: &["getOptionPrecipitationSpeedMultiplier"],
		setters: &["setOptionPrecipitationSpeedMultiplier"],
	},
	Accessors {
		key: "progressBar",
		getters: &[],
		setters: &["setOptionProgressBar"],
	},
	Accessors {
		key: "rackProgress",
		getters: &["getOptionRackProgress"],
		setters: &["setOptionRackProgress"],
	},
	Accessors {
		key: "radialMenuKeyToggle",
		getters: &["getOptionRadialMenuKeyToggle"],
		setters: &["setOptionRadialMenuKeyToggle"],
	},
	Accessors {
		key: "reloadDifficulty",
		getters: &[],
		setters: &["setOptionReloadDifficulty"],
	},
	Accessors {
		key: "reloadRadialInstant",
		getters: &["getOptionReloadRadialInstant"],
		setters: &["setOptionReloadRadialInstant"],
	},
	Accessors {
		key: "renderPrecipIndoors",
		getters: &["isRenderPrecipIndoors"],
		setters: &["setRenderPrecipIndoors"],
	},
	Accessors {
		key: "renderPrecipitation",
		getters: &["getOptionRenderPrecipitation"],
		setters: &["setOptionRenderPrecipitation"],
	},
	Accessors {
		key: "reticleCameraZoom",
		getters: &["getOptionReticleCameraZoom"],
		setters: &["setOptionReticleCameraZoom"],
	},
	Accessors {
		key: "reticleMode",
		getters: &["getOptionReticleMode"],
		setters: &["setOptionReticleMode"],
	},
	Accessors {
		key: "reticleTextureIndex",
		getters: &["getOptionReticleTextureIndex"],
		setters: &["setOptionReticleTextureIndex"],
	},
	Accessors {
		key: "riversideDone",
		getters: &["isRiversideDone"],
		setters: &["setRiversideDone"],
	},
	Accessors {
		key: "screenFilter",
		getters: &["getOptionScreenFilter"],
		setters: &["setOptionScreenFilter"],
	},
	Accessors {
		key: "searchModeOverlayEffect",
		getters: &["getOptionSearchModeOverlayEffect"],
		setters: &["setOptionSearchModeOverlayEffect"],
	},
	Accessors {
		key: "seenNews",
		getters: &["getSeenUpdateText"],
		setters: &["setSeenUpdateText"],
	},
	Accessors {
		key: "shoulderButtonContainerSwitch",
		getters: &["getOptionShoulderButtonContainerSwitch"],
		setters: &["setOptionShoulderButtonContainerSwitch"],
	},
	Accessors {
		key: "showAimTexture",
		getters: &["getOptionShowAimTexture"],
		setters: &["setOptionShowAimTexture"],
	},
	Accessors {
		key: "showChatTimestamp",
		getters: &["isOptionShowChatTimestamp"],
		setters: &["setOptionShowChatTimestamp"],
	},
	Accessors {
		key: "showChatTitle",
		getters: &["isOptionShowChatTitle"],
		setters: &["setOptionShowChatTitle"],
	},
	Accessors {
		key: "showConnectionInfo",
		getters: &["isOptionShowConnectionInfo"],
		setters: &["setOptionShowConnectionInfo"],
	},
	Accessors {
		key: "showCraftingXP",
		getters: &["getOptionShowCraftingXP"],
		setters: &["setOptionShowCraftingXP"],
	},
	Accessors {
		key: "showCursorWhileAiming",
		getters: &["getOptionShowCursorWhileAiming"],
		setters: &["setOptionShowCursorWhileAiming"],
	},
	Accessors {
		key: "showFirstAnimalZoneInfo",
		getters: &["getOptionShowFirstAnimalZoneInfo"],
		setters: &["setOptionShowFirstAnimalZoneInfo"],
	},
	Accessors {
		key: "showFirstTimeSearchTutorial",
		getters: &["isShowFirstTimeSearchTutorial"],
		setters: &["setShowFirstTimeSearchTutorial"],
	},
	Accessors {
		key: "showFirstTimeSneakTutorial",
		getters: &["isShowFirstTimeSneakTutorial"],
		setters: &["setShowFirstTimeSneakTutorial"],
	},
	Accessors {
		key: "showItemModInfo",
		getters: &["getOptionShowItemModInfo"],
		setters: &["setOptionShowItemModInfo"],
	},
	Accessors {
		key: "shownWelcomeMessageVersion",
		getters: &["getShownWelcomeMessageVersion"],
		setters: &["setShownWelcomeMessageVersion"],
	},
	Accessors {
		key: "showReticleTexture",
		getters: &["getOptionShowReticleTexture"],
		setters: &["setOptionShowReticleTexture"],
	},
	Accessors {
		key: "showServerInfo",
		getters: &["isOptionShowServerInfo"],
		setters: &["setOptionShowServerInfo"],
	},
	Accessors {
		key: "showSurvivalGuide",
		getters: &["getOptionShowSurvivalGuide"],
		setters: &["setOptionShowSurvivalGuide"],
	},
	Accessors {
		key: "showValidTargetReticleTexture",
		getters: &["getOptionShowValidTargetReticleTexture"],
		setters: &["setOptionShowValidTargetReticleTexture"],
	},
	Accessors {
		key: "showWelcomeMessage2",
		getters: &["getOptionShowWelcomeMessage"],
		setters: &["setOptionShowWelcomeMessage"],
	},
	Accessors {
		key: "showYourUsername",
		getters: &["isShowYourUsername"],
		setters: &["setShowYourUsername"],
	},
	Accessors {
		key: "sidebarSize",
		getters: &["getOptionSidebarSize"],
		setters: &["setOptionSidebarSize"],
	},
	Accessors {
		key: "simpleClothingTextures",
		getters: &["getOptionSimpleClothingTextures"],
		setters: &["setOptionSimpleClothingTextures"],
	},
	Accessors {
		key: "simpleWeaponTextures",
		getters: &["getOptionSimpleWeaponTextures"],
		setters: &["setOptionSimpleWeaponTextures"],
	},
	Accessors {
		key: "soundVolume",
		getters: &["getOptionSoundVolume"],
		setters: &["setOptionSoundVolume"],
	},
	Accessors {
		key: "temperatureDisplayCelsius",
		getters: &["getOptionDisplayAsCelsius", "getOptionTemperatureDisplayCelsius"],
		setters: &["setOptionDisplayAsCelsius"],
	},
	Accessors {
		key: "termsOfServiceVersion",
		getters: &["getTermsOfServiceVersion"],
		setters: &["setTermsOfServiceVersion"],
	},
	Accessors {
		key: "textureCompression",
		getters: &[],
		setters: &["setOptionTextureCompression"],
	},
	Accessors {
		key: "tieredZombieUpdates",
		getters: &["getOptionTieredZombieUpdates"],
		setters: &["setOptionTieredZombieUpdates"],
	},
	Accessors {
		key: "timedActionGameSpeedReset",
		getters: &["getOptionTimedActionGameSpeedReset"],
		setters: &["setOptionTimedActionGameSpeedReset"],
	},
	Accessors {
		key: "toggleToAim",
		getters: &["isToggleToAim"],
		setters: &["setToggleToAim"],
	},
	Accessors {
		key: "toggleToRun",
		getters: &["isToggleToRun"],
		setters: &["setToggleToRun"],
	},
	Accessors {
		key: "toggleToSprint",
		getters: &["isToggleToSprint"],
		setters: &["setToggleToSprint"],
	},
	Accessors {
		key: "tooltipFont",
		getters: &["getOptionTooltipFont"],
		setters: &["setOptionTooltipFont"],
	},
	Accessors {
		key: "tutorialDone",
		getters: &["isTutorialDone"],
		setters: &["setTutorialDone"],
	},
	Accessors {
		key: "uiRenderFPS",
		getters: &["getOptionUIRenderFPS"],
		setters: &["setOptionUIRenderFPS"],
	},
	Accessors {
		key: "uiRenderOffscreen",
		getters: &["getOptionUIFBO"],
		setters: &["setOptionUIFBO"],
	},
	Accessors {
		key: "updateSneakButton",
		getters: &["getOptionUpdateSneakButton"],
		setters: &["setOptionUpdateSneakButton"],
	},
	Accessors {
		key: "usePhysicsHitReaction",
		getters: &[],
		setters: &["setOptionUsePhysicsHitReaction"],
	},
	Accessors {
		key: "validTargetReticleTextureIndex",
		getters: &["getOptionValidTargetReticleTextureIndex"],
		setters: &["setOptionValidTargetReticleTextureIndex"],
	},
	Accessors {
		key: "vehicleEngineVolume",
		getters: &["getOptionVehicleEngineVolume"],
		setters: &["setOptionVehicleEngineVolume"],
	},
	Accessors {
		key: "vehicleStreamerMode",
		getters: &["getOptionStreamerMode"],
		setters: &["setOptionStreamerMode"],
	},
	Accessors {
		key: "vehiclesWarningShow",
		getters: &["isVehiclesWarningShow"],
		setters: &["setVehiclesWarningShow"],
	},
	Accessors {
		key: "voiceAGCMode",
		getters: &["getOptionVoiceAGCMode"],
		setters: &["setOptionVoiceAGCMode"],
	},
	Accessors {
		key: "voiceEnable",
		getters: &["getOptionVoiceEnable"],
		setters: &[],
	},
	Accessors {
		key: "voiceMode",
		getters: &["getOptionVoiceMode"],
		setters: &["setOptionVoiceMode"],
	},
	Accessors {
		key: "voiceRecordDeviceName",
		getters: &["getOptionVoiceRecordDeviceName"],
		setters: &["setOptionVoiceRecordDeviceName"],
	},
	Accessors {
		key: "voiceVADMode",
		getters: &["getOptionVoiceVADMode"],
		setters: &["setOptionVoiceVADMode"],
	},
	Accessors {
		key: "voiceVolumeMic",
		getters: &["getOptionVoiceVolumeMic"],
		setters: &["setOptionVoiceVolumeMic"],
	},
	Accessors {
		key: "voiceVolumePlayers",
		getters: &["getOptionVoiceVolumePlayers"],
		setters: &["setOptionVoiceVolumePlayers"],
	},
	Accessors {
		key: "vsync",
		getters: &["getOptionVSync"],
		setters: &["setOptionVSync"],
	},
	Accessors {
		key: "worldMapBrightness",
		getters: &["getOptionWorldMapBrightness"],
		setters: &["setOptionWorldMapBrightness"],
	},
	Accessors {
		key: "zoom",
		getters: &["getOptionZoom"],
		setters: &["setOptionZoom"],
	},
	Accessors {
		key: "zoomLevels2x",
		getters: &["getOptionZoomLevels2x"],
		setters: &["setOptionZoomLevels2x"],
	},
];
