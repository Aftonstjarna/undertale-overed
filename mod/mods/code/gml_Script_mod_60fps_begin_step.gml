if (room != global.mod_60fps_last_room)
{
    mod_60fps_reset();
    global.mod_60fps_last_room = room;
    exit;
}

if (!mod_60fps_should_run())
{
    mod_60fps_reset();
    exit;
}

if (global.mod_60fps_active == 0)
{
    global.mod_60fps_active = 1;
    global.mod_60fps_sub = 0;
    if (room_speed == 30)
        room_speed = 60;
}
else
{
    if (room_speed == 30)
        room_speed = 60;
    global.mod_60fps_sub = 1 - global.mod_60fps_sub;
}

if (global.mod_60fps_sub == 0)
{
    with (all)
    {
        if (object_index != obj_time)
        {
            if (variable_instance_exists(id, "mod_60_mid") && mod_60_mid == 1)
            {
                if (variable_instance_exists(id, "mod_60_lx") && variable_instance_exists(id, "mod_60_ly"))
                {
                    x = mod_60_lx;
                    y = mod_60_ly;
                }
                mod_60_mid = 0;
            }
            if (variable_instance_exists(id, "mod_60_saved") && mod_60_saved == 1)
            {
                if (variable_instance_exists(id, "mod_60_lx") && variable_instance_exists(id, "mod_60_ly"))
                {
                    x = mod_60_lx;
                    y = mod_60_ly;
                }
                if (variable_instance_exists(id, "mod_60_px") && variable_instance_exists(id, "mod_60_py"))
                {
                    xprevious = mod_60_px;
                    yprevious = mod_60_py;
                }
                hspeed = mod_60_hs;
                vspeed = mod_60_vs;
                gravity = mod_60_gr;
                friction = mod_60_fr;
                path_speed = mod_60_ps;
                image_speed = mod_60_is;
                mod_60_saved = 0;
            }
            mod_60_px = x;
            mod_60_py = y;
            mod_60_has_prev = 1;
        }
    }
    if (view_enabled && view_visible[0])
    {
        if (variable_global_exists("mod_60fps_cam_mid") && global.mod_60fps_cam_mid == 1)
        {
            view_xview[0] = global.mod_60fps_cam_lx;
            view_yview[0] = global.mod_60fps_cam_ly;
            global.mod_60fps_cam_mid = 0;
        }
        global.mod_60fps_cam_px = view_xview[0];
        global.mod_60fps_cam_py = view_yview[0];
        global.mod_60fps_cam_has_prev = 1;
    }
}
else
{
    with (all)
    {
        if (object_index != obj_time)
        {
            for (var ai = 0; ai < 12; ai += 1)
            {
                if (alarm[ai] > 0)
                    alarm[ai] += 1;
            }
            if (!variable_instance_exists(id, "mod_60_lx") || !variable_instance_exists(id, "mod_60_ly"))
            {
                mod_60_lx = x;
                mod_60_ly = y;
            }
            if (!variable_instance_exists(id, "mod_60_px") || !variable_instance_exists(id, "mod_60_py"))
            {
                mod_60_px = xprevious;
                mod_60_py = yprevious;
            }
            if (!variable_instance_exists(id, "mod_60_saved") || mod_60_saved == 0)
            {
                mod_60_hs = hspeed;
                mod_60_vs = vspeed;
                mod_60_gr = gravity;
                mod_60_fr = friction;
                mod_60_ps = path_speed;
                mod_60_is = image_speed;
                hspeed = 0;
                vspeed = 0;
                gravity = 0;
                friction = 0;
                path_speed = 0;
                image_speed = 0;
                mod_60_saved = 1;
            }
            if (variable_instance_exists(id, "mod_60_mid") && mod_60_mid == 1)
            {
                x = mod_60_lx;
                y = mod_60_ly;
                mod_60_mid = 0;
            }
        }
    }
    if (view_enabled && view_visible[0] && variable_global_exists("mod_60fps_cam_mid") && global.mod_60fps_cam_mid == 1)
    {
        view_xview[0] = global.mod_60fps_cam_lx;
        view_yview[0] = global.mod_60fps_cam_ly;
        global.mod_60fps_cam_mid = 0;
    }
}
