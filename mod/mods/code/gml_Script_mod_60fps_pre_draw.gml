if (!variable_global_exists("mod_60fps_active") || global.mod_60fps_active != 1)
    exit;
if (global.mod_60fps_sub != 0)
    exit;
if (!mod_60fps_should_run())
    exit;

with (all)
{
    if (object_index != obj_time)
    {
        mod_60_lx = x;
        mod_60_ly = y;
        if (!variable_instance_exists(id, "mod_60_px"))
        {
            mod_60_px = x;
            mod_60_py = y;
        }
        if (variable_instance_exists(id, "mod_60_has_prev") && mod_60_has_prev == 1)
        {
            if (abs(mod_60_lx - mod_60_px) <= 64 && abs(mod_60_ly - mod_60_py) <= 64)
            {
                x = (mod_60_px + mod_60_lx) * 0.5;
                y = (mod_60_py + mod_60_ly) * 0.5;
                mod_60_mid = 1;
            }
        }
    }
}

if (view_enabled && view_visible[0])
{
    global.mod_60fps_cam_lx = view_xview[0];
    global.mod_60fps_cam_ly = view_yview[0];
    if (global.mod_60fps_cam_has_prev == 1)
    {
        if (abs(global.mod_60fps_cam_lx - global.mod_60fps_cam_px) <= 64 && abs(global.mod_60fps_cam_ly - global.mod_60fps_cam_py) <= 64)
        {
            view_xview[0] = (global.mod_60fps_cam_px + global.mod_60fps_cam_lx) * 0.5;
            view_yview[0] = (global.mod_60fps_cam_py + global.mod_60fps_cam_ly) * 0.5;
            global.mod_60fps_cam_mid = 1;
        }
    }
}
