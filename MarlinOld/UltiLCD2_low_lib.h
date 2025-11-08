#pragma once

#include <cstdint>
#include <cstddef>

constexpr uint8_t LCD_GFX_WIDTH = 128;
constexpr uint8_t LCD_GFX_HEIGHT = 64;
constexpr uint8_t LCD_FONT_WIDTH = 5;
constexpr uint8_t LCD_FONT_WITH_SPACE_WIDTH = LCD_FONT_WIDTH + 1;

constexpr uint8_t LCD_MAX_TEXT_LINE_LENGTH = LCD_GFX_WIDTH / LCD_FONT_WITH_SPACE_WIDTH;

class LcdLib
{
public:
    LcdLib(const LcdLib&) = delete;
    LcdLib& operator=(const LcdLib&) = delete;

    void init();
    void updateScreen();
    bool updateReady();

    void drawString(uint8_t x, uint8_t y, const char* str);
    void clearString(uint8_t x, uint8_t y, const char* str);
    void drawStringCenter(uint8_t y, const char* str);
    void clearStringCenter(uint8_t y, const char* str);
    void drawStringP(uint8_t x, uint8_t y, const char* pstr);
    void clearStringP(uint8_t x, uint8_t y, const char* pstr);
    void drawStringCenterP(uint8_t y, const char* pstr); // P stands for PROGMEM might wanna overload rathar than multiple
    void clearStringCenterP(uint8_t y, const char* pstr);
    void drawStringCenterAtP(uint8_t x, uint8_t y, const char* pstr);
    void clearStringCenterAtP(uint8_t x, uint8_t y, const char* pstr);
    void drawHorizontalLine(uint8_t x0, uint8_t x1, uint8_t y);
    void drawVerticalLine(uint8_t x, uint8_t y0, uint8_t y1);
    void drawBox(uint8_t x0, uint8_t y0, uint8_t x1, uint8_t y1);
    void drawShade(uint8_t x0, uint8_t y0, uint8_t x1, uint8_t y1);
    void clear();
    void clear(uint8_t x0, uint8_t y0, uint8_t x1, uint8_t y1);
    void invert(uint8_t x0, uint8_t y0, uint8_t x1, uint8_t y1);
    void set();
    void set(uint8_t x0, uint8_t y0, uint8_t x1, uint8_t y1);
    void drawGfx(uint8_t x, uint8_t y, const uint8_t* gfx);
    void clearGfx(uint8_t x, uint8_t y, const uint8_t* gfx);

    void beep();
    void buttonsUpdate();
    void buttonsUpdateInterrupt();
    void ledColor(uint8_t r, uint8_t g, uint8_t b);

    int16_t encoderPosition = 0;
    bool buttonPressed = false;
    bool buttonDown;
};

namespace StringUtils
{
    char* intToString(int i, char* tempBuffer, const char* postFix = nullptr);
    char* intToTimeString(unsigned long i, char* tempBuffer);
    char* floatToString(float f, char* tempBuffer, const char* postFix = nullptr);
}

extern LcdLib lcdLib;
