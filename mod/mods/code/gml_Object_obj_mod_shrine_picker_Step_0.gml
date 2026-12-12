if (confirmed == 1)
{
    fade_timer -= 1;
    if (fade_timer <= 0)
    {
        instance_create(0, 0, obj_persistentfader);
        room_goto(target_room);
    }
    exit;
}

if (buffer > 0)
{
    buffer -= 1;
    exit;
}

var move = 0;
if (keyboard_check_pressed(vk_down) || (variable_global_exists("mod_gp_slot") && global.mod_gp_slot >= 0 && gamepad_button_check_pressed(global.mod_gp_slot, gp_padd)))
{
    move = 1;
    keyboard_clear(vk_down);
}
else if (keyboard_check_pressed(vk_up) || (variable_global_exists("mod_gp_slot") && global.mod_gp_slot >= 0 && gamepad_button_check_pressed(global.mod_gp_slot, gp_padu)))
{
    move = -1;
    keyboard_clear(vk_up);
}
if (move != 0)
{
    cursor = (cursor + move + 4) % 4;
    snd_play(snd_squeak);
}

var back_hit = control_check_pressed(1) || (control_check_pressed(0) && cursor == 3);
if (back_hit)
{
    snd_play(snd_select);
    control_clear(0);
    control_clear(1);
    with (obj_doorXmusicfade)
    {
        touched = 0;
    }
    if (instance_exists(obj_mainchara))
    {
        obj_mainchara.y += 12;
    }
    global.interact = 0;
    instance_destroy();
    exit;
}

if (control_check_pressed(0))
{
    control_clear(0);
    snd_play(snd_select);
    if (cursor == 0) target_room = room_dogshrine;
    else if (cursor == 1) target_room = room_dogshrine_ruined;
    else target_room = room_dogshrine_xbox;

    confirmed = 1;
    fade_timer = 13;
    global.entrance = 24;
    global.interact = 3;
    instance_create(0, 0, obj_unfader);
    if (global.flag[7] == 0)
    {
        instance_create(0, 0, obj_musfadeout);
    }
}
