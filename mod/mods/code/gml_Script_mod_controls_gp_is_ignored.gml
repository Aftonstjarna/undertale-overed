// Returns 1 if controller slot argument0 is a non-gamepad virtual/keyboard/mouse DirectInput device.
var slot = argument0;
if (slot < 4)
{
    return 0;
}
var desc = string_lower(gamepad_get_description(slot));
if (string_pos("keyboard", desc) > 0
    || string_pos("keychron", desc) > 0
    || string_pos("mouse", desc) > 0
    || string_pos("touch", desc) > 0
    || string_pos("extest", desc) > 0
    || string_pos("ydotool", desc) > 0
    || string_pos("steamos-manager", desc) > 0
    || string_pos("consumer", desc) > 0)
{
    return 1;
}
return 0;
