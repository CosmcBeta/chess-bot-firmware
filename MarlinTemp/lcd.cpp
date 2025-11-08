#include "lcd.hpp"

#define SERIAL_CONTROL_TIMEOUT 5000
// coefficient for the exponential moving average
#define ALPHA 0.05f
#define ONE_MINUS_ALPHA 0.95f
