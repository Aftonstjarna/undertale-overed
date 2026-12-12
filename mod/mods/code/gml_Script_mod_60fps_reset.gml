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
        mod_60_has_prev = 0;
    }
}

if (variable_global_exists("mod_60fps_cam_mid") && global.mod_60fps_cam_mid == 1)
{
    if (view_enabled && view_visible[0])
    {
        view_xview[0] = global.mod_60fps_cam_lx;
        view_yview[0] = global.mod_60fps_cam_ly;
    }
    global.mod_60fps_cam_mid = 0;
}
global.mod_60fps_cam_has_prev = 0;

if (variable_global_exists("mod_60fps_active") && global.mod_60fps_active != 0)
{
    global.mod_60fps_active = 0;
    global.mod_60fps_sub = 0;
    if (room_speed == 60)
        room_speed = 30;
}
