using System.Globalization;
using System.Runtime.InteropServices;
using OSPSuite.Core.Domain;
using OSPSuite.R;
using OSPSuite.R.Services;
using SimulationRunOptions = OSPSuite.R.Domain.SimulationRunOptions;

if (args.Length != 3)
    throw new ArgumentException("Expected the OSP library directory, simple.pkml, and output CSV path.");
if (!OperatingSystem.IsMacOS() || RuntimeInformation.ProcessArchitecture != Architecture.Arm64)
    throw new PlatformNotSupportedException("This capture uses the pinned Apple Silicon OSP release.");

CultureInfo.CurrentCulture = CultureInfo.InvariantCulture;
var lib = Path.GetFullPath(args[0]);
var modelFile = Path.GetFullPath(args[1]);
var outputFile = Path.GetFullPath(args[2]);

foreach (var name in new[] { "FuncParserNative", "SimModelNative", "SimModelSolver_CVODES" })
    NativeLibrary.Load(Path.Combine(lib, $"libOSPSuite.{name}.dylib"));

Api.InitializeOnce(new ApiConfig
{
    DimensionFilePath = Path.Combine(lib, "OSPSuite.Dimensions.xml"),
    PKParametersFilePath = Path.Combine(lib, "OSPSuite.PKParameters.xml"),
});

var temp = Directory.CreateTempSubdirectory("panacea-mobi-");
try
{
    var capture = Path.Combine(temp.FullName, "capture.csv");
    var finer = Path.Combine(temp.FullName, "finer.csv");
    Run(capture, absTol: 1e-13, relTol: 1e-12);
    Run(finer, absTol: 1e-14, relTol: 1e-13);
    if (!File.ReadAllBytes(capture).AsSpan().SequenceEqual(File.ReadAllBytes(finer)))
        throw new InvalidDataException("Tighter CVODES tolerances changed the exported trajectory.");
    File.Copy(capture, outputFile);
}
finally
{
    temp.Delete(recursive: true);
}

void Run(string destination, double absTol, double relTol)
{
    var simulation = Api.GetSimulationPersister().LoadSimulation(modelFile, false);
    simulation.Settings.Solver.AbsTol = absTol;
    simulation.Settings.Solver.RelTol = relTol;
    foreach (var path in new[] { "Organism|Liver|A|Concentration", "Organism|A|Concentration" })
        simulation.OutputSelections.AddOutput(new QuantitySelection(path, QuantityType.Parameter));

    var results = Api.GetSimulationRunner().Run(new SimulationRunArgs
    {
        Simulation = simulation,
        SimulationRunOptions = new SimulationRunOptions
        {
            CheckForNegativeValues = true,
            AutoReduceTolerances = false,
            ShowProgress = false,
        },
    });
    Api.GetSimulationResultsTask().ExportResultsToCSV(results, simulation, destination);
}
