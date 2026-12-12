if (!variable_global_exists("mod_60fps") || global.mod_60fps == 0)
    return 0;
if (!instance_exists(obj_time))
    return 0;
if (obj_time.started != 1 || obj_time.paused != 0)
    return 0;
if (instance_exists(OBJ_WRITER))
    return 0;
if (global.inbattle == 0 && global.interact == 0 && instance_exists(obj_mainchara))
    return 1;
if (global.inbattle == 1 && global.mnfight == 2 && instance_exists(obj_heart))
    return 1;
return 0;
