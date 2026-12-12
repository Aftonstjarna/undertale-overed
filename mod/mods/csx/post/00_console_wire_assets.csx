using System;
using System.Collections.Generic;
using System.IO;
using UndertaleModLib;
using UndertaleModLib.Compiler;
using UndertaleModLib.Models;

void AssignSprite(string objName, string sprName)
{
    var obj = Data.GameObjects.ByName(objName);
    var spr = Data.Sprites.ByName(sprName);
    if (obj != null && spr != null)
        obj.Sprite = spr;
}

AssignSprite("obj_hearthalf", "spr_heart_lefthalf");
AssignSprite("obj_mewmew_body", "spr_boss_mewmew_idle");
AssignSprite("obj_halfbullet_gen", "spr_heart_posmarker");
AssignSprite("obj_mewmew_boss", "spr_boss_mewmew_idle");
AssignSprite("obj_dogshrine2", "spr_ds2_mascot2");
AssignSprite("obj_halfbullet", "spr_mmbul_full");
AssignSprite("obj_dogshrine_door", "spr_ds2_switchdoor");
AssignSprite("obj_mewmew_npc", "spr_npc_mewmew");
AssignSprite("obj_dogdozer", "spr_dogdozer");
AssignSprite("obj_dogshrine3", "spr_ds2_mascot2");
AssignSprite("obj_inuslot", "spr_inuslot1");
AssignSprite("obj_ds3_particle", "spr_inuslot_particle1");
AssignSprite("obj_ds3_box", "spr_ds3_cashbox");

UndertaleBackground EnsureBgFromSprite(string bgName, string sprName)
{
    var existing = Data.Backgrounds.ByName(bgName);
    var spr = Data.Sprites.ByName(sprName);
    UndertaleTexturePageItem tpag = (spr != null && spr.Textures.Count > 0) ? spr.Textures[0].Texture : null;
    if (existing != null)
    {
        if (existing.Texture == null && tpag != null)
            existing.Texture = tpag;
        return existing;
    }
    var bg = new UndertaleBackground
    {
        Name = Data.Strings.MakeString(bgName),
        Transparent = false,
        Smooth = false,
        Preload = false,
        Texture = tpag
    };
    Data.Backgrounds.Add(bg);
    return bg;
}

var bgRuined = EnsureBgFromSprite("bg_shrinemockup", "bg_shrinemockup");
var bgXbox = EnsureBgFromSprite("bg_shrinemockup_3", "bg_shrinemockup_3");

void BindRoomBackground(string roomName, UndertaleBackground bg)
{
    var rm = Data.Rooms.ByName(roomName);
    if (rm == null || bg == null || bg.Texture == null) return;
    if (rm.Backgrounds.Count > 0)
    {
        rm.Backgrounds[0].Enabled = true;
        rm.Backgrounds[0].Foreground = false;
        rm.Backgrounds[0].BackgroundDefinition = bg;
        rm.Backgrounds[0].X = 0;
        rm.Backgrounds[0].Y = 0;
        rm.Backgrounds[0].TiledHorizontally = false;
        rm.Backgrounds[0].TiledVertically = false;
        rm.Backgrounds[0].Stretch = false;
    }
}

BindRoomBackground("room_dogshrine_ruined", bgRuined);
BindRoomBackground("room_dogshrine_xbox", bgXbox);

void EnsureCollisionEvent(string selfObjName, string otherObjName, string gmlFile, CodeImportGroup importGroup)
{
    var selfObj = Data.GameObjects.ByName(selfObjName);
    var otherObj = Data.GameObjects.ByName(otherObjName);
    if (selfObj == null || otherObj == null)
        throw new Exception($"Missing GameObject for collision {selfObjName} <-> {otherObjName}");

    string gmlPath = Path.Combine("mods", "code", "collision", gmlFile);
    if (!File.Exists(gmlPath))
        throw new Exception($"Missing collision GML file: {gmlPath}");

    uint otherIdx = (uint)Data.GameObjects.IndexOf(otherObj);
    string codeName = $"gml_Object_{selfObjName}_Collision_{otherIdx}";
    var code = Data.Code.ByName(codeName);
    if (code == null)
    {
        code = new UndertaleCode
        {
            Name = Data.Strings.MakeString(codeName)
        };
        Data.Code.Add(code);
        if (Data.CodeLocals != null && Data.CodeLocals.ByName(codeName) == null)
        {
            var locals = new UndertaleCodeLocals
            {
                Name = code.Name
            };
            locals.Locals.Add(new UndertaleCodeLocals.LocalVar
            {
                Name = Data.Strings.MakeString("arguments"),
                Index = 0
            });
            Data.CodeLocals.Add(locals);
            code.LocalsCount = 1;
        }
    }

    string gmlText = File.ReadAllText(gmlPath);
    importGroup.QueueReplace(code, gmlText);

    var collList = selfObj.Events[(int)EventType.Collision];
    foreach (var ev in collList)
    {
        if (ev.EventSubtype == otherIdx)
        {
            if (ev.Actions.Count == 0)
                ev.Actions.Add(new UndertaleGameObject.EventAction { CodeId = code });
            else
                ev.Actions[0].CodeId = code;
            return;
        }
    }
    var newEv = new UndertaleGameObject.Event { EventSubtype = otherIdx };
    newEv.Actions.Add(new UndertaleGameObject.EventAction { CodeId = code });
    collList.Add(newEv);
}

var collImportGroup = new CodeImportGroup(Data, null, defaultDecompSettings);
EnsureCollisionEvent("obj_hearthalf", "obj_halfbullet", "obj_hearthalf_Collision_obj_halfbullet.gml", collImportGroup);
EnsureCollisionEvent("obj_dogdozer", "obj_dogmarker", "obj_dogdozer_Collision_obj_dogmarker.gml", collImportGroup);
collImportGroup.Import(true);

Console.WriteLine("00_console_wire_assets: wired sprites, backgrounds, and collision events.");
