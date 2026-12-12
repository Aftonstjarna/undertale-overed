using System;
using System.Collections.Generic;
using System.Linq;
using UndertaleModLib;
using UndertaleModLib.Models;
using UndertaleModLib.Compiler;

var asm = @"pushglb.v global.mod_60fps_sub
pushi.e 1
cmp.i.v EQ
bf [end]
exit.i
:[end]";

var guardTemplate = Assembler.Assemble(asm, Data);
int deltaBytes = 0;
foreach (var instr in guardTemplate)
{
    deltaBytes += (int)(instr.CalculateInstructionSize() * 4);
}

int patchedCount = 0;
foreach (var code in Data.Code)
{
    if (code == null || code.ParentEntry != null || code.Instructions.Count == 0)
        continue;

    string cname = code.Name.Content;
    if (!cname.StartsWith("gml_Object_", StringComparison.Ordinal))
        continue;
    if (cname.StartsWith("gml_Object_obj_time_", StringComparison.Ordinal))
        continue;

    bool isTarget = cname.EndsWith("_Step_0", StringComparison.Ordinal)
        || cname.EndsWith("_Step_1", StringComparison.Ordinal)
        || cname.EndsWith("_Step_2", StringComparison.Ordinal)
        || cname.Contains("_Alarm_")
        || cname.Contains("_Collision_");
    if (!isTarget)
        continue;

    var prefix = Assembler.Assemble(asm, Data);
    var combined = new List<UndertaleInstruction>(prefix.Count + code.Instructions.Count);
    combined.AddRange(prefix);
    combined.AddRange(code.Instructions);

    code.Instructions.Clear();
    uint addr = 0;
    foreach (var instr in combined)
    {
        addr += instr.CalculateInstructionSize();
        code.Instructions.Add(instr);
    }
    code.Length = addr * 4;

    if (code.ChildEntries != null)
    {
        foreach (var child in code.ChildEntries)
        {
            child.Offset = (uint)(child.Offset + deltaBytes);
        }
    }
    patchedCount++;
}

// Verify gml_Object_obj_mainchara_Step_0 bytecode guard didn't corrupt ChildEntries or Addresses
Console.WriteLine($"01_60fps_subframe_guard: prepended guard (+{deltaBytes}B) to {patchedCount} object event scripts.");
