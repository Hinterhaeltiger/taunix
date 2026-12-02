using System;

// Smoke clockd | accountsd | services. Exit code 0 and "ok": every step saw what it expected.
switch (args.Length > 0 ? args[0] : "")
{
    case "clockd": ClockdTest.Run(); break;
    case "accountsd": AccountsdTest.Run(); break;
    case "services": ServicesTest.Run(); break;
    default: Console.Error.WriteLine("usage: Smoke clockd|accountsd|services"); return 2;
}
Console.WriteLine("ok");
return 0;
