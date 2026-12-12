if (!variable_global_exists("ach_count"))
{
    mod_achievements_init();
}
if (argument_count >= 1)
{
    var trophy_id = argument[0];
    for (var i = 0; i < global.ach_count; i += 1)
    {
        if (global.ach_id[i] == trophy_id)
        {
            return global.ach_unlocked[i];
        }
    }
    return 0;
}
return 1;
