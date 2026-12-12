// Updates PC display geometry, room-clamped widescreen camera, and console border activation.
if (global.osflavor > 2)
{
    exit;
}

if (!variable_global_exists("mod_display_mode"))
{
    global.mod_display_mode = 1;
}
if (!variable_global_exists("mod_display_last_mode"))
{
    global.mod_display_last_mode = -1;
}
if (!variable_global_exists("mod_display_wide_active"))
{
    global.mod_display_wide_active = 0;
}

if (global.mod_display_mode != global.mod_display_last_mode)
{
    if (!window_get_fullscreen())
    {
        if (global.mod_display_mode == 0)
            window_set_size(640, 480);
        else
            window_set_size(960, 540);
        window_center();
    }
    global.mod_display_last_mode = global.mod_display_mode;
}

var is_wide_room = (global.mod_display_mode == 2)
    && (global.inbattle == 0)
    && view_enabled
    && view_visible[0]
    && (room >= room_area1)
    && (room <= room_icecave1)
    && (room != room_dogshrine)
    && (room_width > 320)
    && (view_hview[0] == 240);

if (is_wide_room)
{
    var tw = floor(min(room_width, 426) / 2) * 2;
    if (tw < 320)
        tw = 320;
    if (view_wview[0] != tw)
    {
        view_wview[0] = tw;
        view_wport[0] = tw * 2;
        view_hport[0] = 480;
    }
    if (surface_exists(application_surface))
    {
        if (surface_get_width(application_surface) != (tw * 2) || surface_get_height(application_surface) != 480)
            surface_resize(application_surface, tw * 2, 480);
    }
    global.mod_display_wide_active = 1;
}
else
{
    if (global.mod_display_wide_active != 0)
    {
        if (view_enabled && view_visible[0] && view_hview[0] == 240 && view_wview[0] != 320)
        {
            view_wview[0] = 320;
            view_wport[0] = 640;
            view_hport[0] = 480;
        }
        global.mod_display_wide_active = 0;
    }
    if (surface_exists(application_surface))
    {
        if (surface_get_width(application_surface) != 640 || surface_get_height(application_surface) != 480)
            surface_resize(application_surface, 640, 480);
    }
}

var want_border = (global.mod_display_mode == 1 || (global.mod_display_mode == 2 && global.mod_display_wide_active == 0))
    && (global.screen_border_id != 0);
scr_enable_screen_border(want_border);
