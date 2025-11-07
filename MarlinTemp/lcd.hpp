#pragma once

#include <cstdint>

enum class LEDMode : uint8_t
{
    AlwaysOn = 0,
    AlwaysOff = 1,
    WhilePrinting = 2,
    BlinkWhenDone = 3
};


class LCD
{
public:
    LCD(const LCD&) = delete;
    LCD& operator=(const LCD&) = delete;


    void init();
    void update();
    void buttonsUpdate();
    void mainMenu();
    void doCoolDown();

    void setStatus(const char* message) {}
    void resetAlertLevel() {}
    void buzz(long duration, uint16_t frequency) {}


    unsigned long lastSerialCommandTime = 0;
    uint8_t ledBrightnessLevel = 0;
    LEDMode ledMode = LEDMode::AlwaysOn;
};

#define LCD_MESSAGEPGM(x)
#define LCD_ALERTMESSAGEPGM(x)

extern LCD lcd;
