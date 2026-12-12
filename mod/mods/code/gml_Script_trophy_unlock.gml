var trophy_id = argument0;
if (!variable_global_exists("ach_count"))
{
    mod_achievements_init();
}

var found = -1;
for (var i = 0; i < global.ach_count; i += 1)
{
    if (global.ach_id[i] == trophy_id)
    {
        found = i;
        break;
    }
}
if (found < 0)
{
    exit;
}
if (global.ach_unlocked[found] != 0)
{
    exit;
}

global.ach_unlocked[found] = 1;
global.ach_q[global.ach_q_tail] = found;
global.ach_q_tail = (global.ach_q_tail + 1) % 64;

if (found != 0 && global.ach_unlocked[0] == 0)
{
    var all_done = 1;
    for (var j = 1; j < global.ach_count; j += 1)
    {
        if (global.ach_unlocked[j] == 0)
        {
            all_done = 0;
            break;
        }
    }
    if (all_done == 1)
    {
        global.ach_unlocked[0] = 1;
        global.ach_q[global.ach_q_tail] = 0;
        global.ach_q_tail = (global.ach_q_tail + 1) % 64;
    }
}

mod_achievements_save();
