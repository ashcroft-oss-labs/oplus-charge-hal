// Reference V12 AIDL reconstructed from vendor.oplus.hardware.charger-V12-ndk.so
// Version: 12 | Hash: 868f0bbef40e886a9d0f2c16520c828858cc2980
package vendor.oplus.hardware.charger;

import vendor.oplus.hardware.charger.ChgFuncFlag;
import vendor.oplus.hardware.charger.testKitFeatureTestResult;

@VintfStability
interface ICharger {
    int VolDividerIcWorkModeSet(in String arg0); // tx 1
    int chgExchangeMesgInit(); // tx 2
    int chgExchangeSohMesgInit(); // tx 3
    int getAcType(); // tx 4
    int getBattAuthenticate(); // tx 5
    int getBattPPSChgIng(); // tx 6
    int getBattPPSChgPower(); // tx 7
    String getBattParamNoplug(); // tx 8
    int getBattShortIcOtpStatus(); // tx 9
    int getBattSubCurrent(); // tx 10
    int getBattVoocChgIng(); // tx 11
    int getBatteryVoltageNow(); // tx 12
    String getBccCsvData(); // tx 13
    int getBccExpStatus(); // tx 14
    String getBmsHeatingRunningStatus(); // tx 15
    int getBmsHeatingStatus(); // tx 16
    String getChargerControl(); // tx 17
    int getChargerCoolDown(); // tx 18
    int getChargerCriticalLog(); // tx 19
    int getChargerIdVolt(); // tx 20
    int getChargerLog(); // tx 21
    int getCustomSelectChgMode(); // tx 22
    String getDevinfoFastchg(); // tx 23
    int getFastCharge(); // tx 24
    int getParallelChgMosTestResult(); // tx 25
    int getPsyAcOnline(); // tx 26
    int getPsyBatteryCC(); // tx 27
    int getPsyBatteryCurrentNow(); // tx 28
    int getPsyBatteryFcc(); // tx 29
    int getPsyBatteryHmac(); // tx 30
    int getPsyBatteryLevel(); // tx 31
    int getPsyBatteryNotify(); // tx 32
    int getPsyBatteryPchg(); // tx 33
    int getPsyBatteryPchgResetCount(); // tx 34
    int getPsyBatteryRm(); // tx 35
    int getPsyBatteryShortFeature(); // tx 36
    int getPsyBatteryShortStatus(); // tx 37
    String getPsyBatteryStatus(); // tx 38
    int getPsyBatteryTemp(); // tx 39
    int getPsyChargeTech(); // tx 40
    int getPsyFastChgType(); // tx 41
    int getPsyInputCurrent(); // tx 42
    int getPsyOtgOnline(); // tx 43
    int getPsyOtgSwitch(); // tx 44
    int getPsyPcPortOnline(); // tx 45
    int getPsyQGVbatDeviation(); // tx 46
    int getPsyTypeOrientation(); // tx 47
    int getPsyUsbOnline(); // tx 48
    int getPsyUsbStatus(); // tx 49
    String getPsyWirelessRX(); // tx 50
    String getPsyWirelessRxVersion(); // tx 51
    String getPsyWirelessTX(); // tx 52
    String getPsyWirelessTxVersion(); // tx 53
    int getQgVbatDeviation(); // tx 54
    String getQuickModeGain(); // tx 55
    String getReserveSocDebug(); // tx 56
    int getSmartChgMode(); // tx 57
    int getUIsohValue(); // tx 58
    String getUisohDebugParameterInfo(); // tx 59
    int getUsbInputCurrentNow(); // tx 60
    int getUsbPrimalType(); // tx 61
    int getWiredOtgOnline(); // tx 62
    int getWirelessAdapterPower(); // tx 63
    int getWirelessCapacity(); // tx 64
    int getWirelessChargePumpEn(); // tx 65
    int getWirelessCurrentNow(); // tx 66
    String getWirelessDeviated(); // tx 67
    int getWirelessOnline(); // tx 68
    int getWirelessPenPresent(); // tx 69
    int getWirelessPtmcId(); // tx 70
    int getWirelessRXEnable(); // tx 71
    int getWirelessRealType(); // tx 72
    String getWirelessTXEnable(); // tx 73
    int getWirelessUserSleepMode(); // tx 74
    int getWirelessVoltageNow(); // tx 75
    String healthd_update_ui_soc_decimal(); // tx 76
    int nightstandby(in int arg0); // tx 77
    int notifyScreenStatus(in int arg0); // tx 78
    String queryChargeInfo(); // tx 79
    int setChargeEMMode(in String arg0); // tx 80
    int setChargerControl(in String arg0); // tx 81
    int setChargerCoolDown(in String arg0); // tx 82
    int setChargerCriticalLog(in String arg0); // tx 83
    int setChargerCycle(in String arg0); // tx 84
    int setChargerFactoryModeTest(in String arg0); // tx 85
    int setChargerLog(in String arg0); // tx 86
    int setChgStatusToBcc(in int arg0); // tx 87
    int setCustomSelectChgMode(in int arg0, in boolean arg1); // tx 88
    int setFastchgFwUpdate(in String arg0); // tx 89
    int setPsyMmiChgEn(in String arg0); // tx 90
    int setPsyOtgSwitch(in String arg0); // tx 91
    int setReserveSocDebug(in String arg0); // tx 92
    int setShipMode(in String arg0); // tx 93
    int setSmartChgMode(in String arg0); // tx 94
    int setSmartCoolDown(in int arg0, in int arg1, in String arg2); // tx 95
    int setTbattPwrOff(in String arg0); // tx 96
    int setUisohDebugInfo(in String arg0); // tx 97
    int setUsbPrimalType(in String arg0); // tx 98
    int setWirelessChargePumpEn(in String arg0); // tx 99
    int setWirelessFtmMode(in String arg0); // tx 100
    int setWirelessIconDelay(in String arg0); // tx 101
    int setWirelessIdtAdcTest(in String arg0); // tx 102
    int setWirelessPenSoc(in String arg0); // tx 103
    int setWirelessRXEnable(in String arg0); // tx 104
    int setWirelessTXEnable(in String arg0); // tx 105
    int setWirelessUserSleepMode(in String arg0); // tx 106
    int setWlsThirdPartitionInfo(in String arg0); // tx 107
    testKitFeatureTestResult testKitFeatureTest(in int arg0); // tx 108
    String testKitGetFeatureList(); // tx 109
    String testKitGetFeatureName(in int arg0); // tx 110
    int testKitGetFeatureNum(); // tx 111
    int updateUiSohToPartion(); // tx 112
    String queryWlsPencilInfo(); // tx 113
    String getChgOlcConfig(); // tx 114
    int setChgOlcConfig(in String arg0); // tx 115
    int setSuperEnduranceStatus(in String arg0); // tx 116
    int setSuperEnduranceCount(in String arg0); // tx 117
    int setBobStatus(in String arg0); // tx 118
    int setPsySlowChgEn(in String arg0); // tx 119
    int getCpVbatDeviation(); // tx 120
    int setBatteryLogPush(in String arg0); // tx 121
    int getChargingModeInGsmCall(); // tx 122
    int setChargingModeInGsmCall(in String arg0); // tx 123
    int setChgRusConfig(in String arg0); // tx 124
    String getPsyBatterySN(); // tx 125
    String getBattGaugeInfo(); // tx 126
    int setChgConfig(in ChgFuncFlag arg0, in String arg1, in int arg2); // tx 127
    String getChgConfig(in ChgFuncFlag arg0, in String arg1, in int arg2); // tx 128
    int setUsbEyeDiagram(in int arg0, in String arg1, in boolean arg2); // tx 129
    String getUsbCurrentEyeDiagram(in int arg0); // tx 130
    String queryRgcpHboostInfo(); // tx 131
    String setCV(in int arg0, in int arg1); // tx 132
    String getDeepSleepClustersSleepWake(); // tx 133
    String getPowerbankInfo(in String arg0, in int arg1); // tx 134
}
