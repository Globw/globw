//! Built-in procedures and functions beyond input/output and lists: the
//! graphics window, dialog boxes, colors, random numbers, time and the
//! standard library. The checker reads their signatures here; the VM calls
//! `Env::call`.

use web_time::{Instant, SystemTime, UNIX_EPOCH};

use crate::canvas::parse_color;
use crate::dialogs;
use crate::fonts::Fonts;
use crate::graphics::Graphics;
use crate::library;
use crate::render3d::Vec3;
use crate::tir::BaseType::{self, Bool, Int, Real, Str};
use crate::tir::{join, Type};
use crate::vm::Value;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Builtin {
    // graphics, dialogs and basics
    Window,
    Open,
    Show,
    Clear,
    Rect,
    Circle,
    Line,
    Text,
    Key,
    MouseX,
    MouseY,
    Click,
    Message,
    Confirm,
    Ask,
    Rgb,
    Random,
    Time,
    Camera,
    Rotate,
    Cube,
    Box3,
    Sphere,
    Triangle3,
    Gpu3d,
    Gpu3dActive,
    Sin,
    Cos,
    Sqrt,
    Round,
    Font,
    TextWidth,
    // standard library: conversions
    ToInt,
    ToFloat,
    ToText,
    Format,
    EnumText, Same,
    Char,
    Code,
    ToHex,
    ToBinary,
    // math
    Absolute,
    Minimum,
    Maximum,
    Power,
    Floor,
    Ceiling,
    Truncate,
    RoundTo,
    Exponential,
    Logarithm,
    Tan,
    Arcsin,
    Arccos,
    Arctan,
    Arctan2,
    Pi,
    RandomFloat,
    // strings
    Uppercase,
    Lowercase,
    Trim,
    Find,
    Count,
    Replace,
    Split,
    Join,
    StartsWith,
    EndsWith,
    Substring,
    Contains,
    // collections
    Sum,
    IndexOf,
    Sort,
    Reverse,
    Insert,
    TakeLast,
    ClearList,
    // sets
    Add,
    Discard,
    ToList,
    // dictionaries
    HasKey,
    Get,
    RemoveKey,
    Keys,
    Values,
    // files
    ReadFile,
    Expect, ExpectEqual,
    ReadLines,
    WriteFile,
    AppendFile,
    FileExists,
    // system
    Wait,
    Today,
    Now,
    Stop,
    // module "text" (regular expressions)
    TextMatches,
    TextFind,
    TextReplaceAll,
    TextAll,
    // module "hash" (digests)
    HashSha256,
    HashSha512,
    // module "web" (http requests)
    WebGet,
    // module "data" (JSON)
    DataText,
    DataNumber,
    DataFlag,
    DataHas,
    DataSize,
    DataKeys,
    DataToJson,
    // module "clock" (dates and times)
    ClockStamp,
    ClockFormat,
    ClockParse,
    // module "encode" (base64)
    EncodeBase64,
    EncodeFromBase64,
    // module "shell" (run a system command)
    ShellRun,
    // module "ui" (open a web UI in the browser)
    UiOpen,
    UiApp,
    UiServe,
    // module "ffi" (call C functions from a native shared library)
    FfiOpen,
    FfiInt,
    FfiInt32,
    FfiReal,
    FfiCstr,
    FfiRead,
    FfiBuffer,
    FfiCallInt,
    FfiCallReal,
    FfiAlloc,
    FfiPokeInt,
    FfiPokeI32,
    FfiPokeReal,
    FfiPeekInt,
    FfiPeekI32,
    FfiPeekReal,
    // module "pylib" (Python's libraries, through the Python installed on the computer)
    PyVersion,
    PyModule,
    PyEval,
    PyRun,
    PyGet,
    PySet,
    PyShare,
    PyCall,
    PyMethod,
    PyCallWith,
    PyMethodWith,
    PyValue,
    PyItem,
    PyLen,
    PyIsNone,
    PyToInt,
    PyToReal,
    PyToText,
    PyToBool,
    PyToInts,
    PyToReals,
    PyToTexts,
    PyToNungw,
    PyFree,
    PyPathCall,
    PyPathCallNamed,
    PyCallNamed,
    PyMethodNamed,
    PyPathGet,
    // module "math" (extra maths)
    MathGcd,
    MathLcm,
    MathFactorial,
    MathIsPrime,
    MathSign,
    MathHypot,
    MathClamp,
    MathCbrt,
    // module "bits" (bitwise operations)
    BitsAnd,
    BitsOr,
    BitsXor,
    BitsNot,
    BitsLeft,
    BitsRight,
    BitsOnes,
    // module "base" (number bases)
    BaseTo,
    BaseFrom,
    // module "roman" (Roman numerals)
    RomanTo,
    RomanFrom,
    // module "temp" (temperatures)
    
    
    // module "angle"
    AngleToRadians,
    AngleToDegrees,
    AngleNormalize,
    // module "percent"
    PercentOf,
    PercentChange,
    // module "geom" (areas and volumes)
    GeomCircleArea,
    GeomRectArea,
    GeomTriangleArea,
    GeomSphereVolume,
    GeomCubeVolume,
    // module "length" (unit conversions)
    
    
    // module "weight"
    
    // module "size" (byte sizes)
    SizeHuman,
    // module "duration"
    DurationHuman,
    // module "geo" (coordinates)
    GeoDistance,
    // module "ordinal"
    OrdinalOf,
    // module "fib" (Fibonacci)
    FibAt,
    // module "prime"
    PrimeNext,
    PrimeNth,
    // module "str" (more strings)
    StrRepeat,
    StrReverse,
    StrPadLeft,
    StrPadRight,
    StrCenter,
    // module "hex"
    HexEncode,
    HexDecode,
    // module "url"
    UrlEncode,
    UrlDecode,
    // module "case" (naming styles)
    CaseTitle,
    CaseSnake,
    CaseCamel,
    CaseKebab,
    // module "slug"
    SlugMake,
    // module "ascii" (character classes)
    AsciiIsDigit,
    AsciiIsAlpha,
    AsciiIsSpace,
    AsciiIsUpper,
    AsciiIsLower,
    // module "morse"
    MorseEncode,
    MorseDecode,
    // module "caesar" (cipher)
    CaesarEncode,
    CaesarDecode,
    // module "rot13"
    Rot13Apply,
    // module "leet"
    // module "nato" (phonetic alphabet)
    NatoEncode,
    // module "color"
    ColorHex,
    ColorGray,
    ColorInvert,
    // module "valid" (validation)
    ValidEmail,
    ValidInteger,
    ValidNumber,
    // module "luhn"
    LuhnValid,
    // module "isbn"
    IsbnValid,
    // module "uuid"
    UuidMake,
    // module "crc" (checksum)
    CrcValue,
    // module "env" (environment variables)
    EnvGet,
    EnvHas,
    EnvSet,
    // module "path" (file paths)
    PathJoin,
    PathName,
    PathStem,
    PathExtension,
    PathParent,
    PathIsAbsolute,
    // module "os"
    OsName,
    OsArch,
    OsFamily,
    // module "dir" (folders)
    DirList,
    DirMake,
    DirCurrent,
    DirExists,
    // module "file" (file operations)
    FileSize,
    FileCopy,
    FileRename,
    FileModified,
    FileDelete,
    // module "tmp"
    TmpPath,
    // module "args" (program arguments)
    ArgsCount,
    ArgsGet,
    // module "csv"
    CsvFields,
    CsvLine,
    // module "stats"
    StatsMean,
    StatsMedian,
    StatsStdev,
    // module "tax"
    TaxAdd,
    TaxRemove,
    // module "compass"
    CompassDirection,

    // ---- batch A: unit conversions ----
    
    
    
    
    
    
    
    
    GainToDb, DbToGain,
    BpmToMs, MsToBpm,
    

    // ---- batch B: maths ----
    HyperSinh, HyperCosh, HyperTanh,
    AhyperAsinh, AhyperAcosh, AhyperAtanh,
    LogsTwo, LogsTen, LogsNatural,
    TrigxSec, TrigxCsc, TrigxCot,
    ChooseCombinations, ChoosePermutations,
    SeqTriangular, SeqSquare, SeqCube, SeqCatalan, SeqTetrahedral,
    ModularPow,
    LerpBetween, LerpMapRange,
    RoundingUp, RoundingDown, RoundingHalfUp, RoundingToMultiple,
    Vec2Length, Vec2Dot, Vec2Angle,
    Vec3Length, Vec3Dot,
    ComplexAbs, ComplexArg,
    ParityIsEven, ParityIsOdd,
    DivisibleBy,
    DigitsSum, DigitsCount, DigitsReverse,
    CollatzSteps,
    PerfectIs,
    ArmstrongIs,
    PalindromeText, PalindromeNumber,
    RangeContains,
    PointDistance, PointManhattan,
    SlopeBetween,
    RootSquare, RootNth,

    // ---- batch C: more text ----
    CountWords, CountLines, CountChars, CountVowels,
    TruncateTo, TruncateWords,
    IndentBy,
    StripPrefix, StripSuffix,
    MaskAll, MaskMiddle,
    InitialsOf,
    AcronymOf,
    AtbashApply,
    VigenereEncode, VigenereDecode,
    Rot47Apply,
    BinEncode, BinDecode,
    Base32Encode, Base32Decode,
    HtmlEscape, HtmlUnescape,
    WordsReverse, WordsFirst, WordsLast,
    UnicodeCodepoint, UnicodeFromCodepoint, UnicodeSize,
    NormalizeSpaces,
    AnagramOf,
    QuoteAdd,
    RleEncode, RleDecode,
    WrapAt,
    

    // ---- batch D: science, finance, geometry, dates ----
    BmiValue, BmiCategory,
    OhmVoltage, OhmCurrent, OhmResistance, 
    PhysicsForce, PhysicsKinetic, PhysicsMomentum,
    WaveFrequency, WaveWavelength, WavePeriod,
    GravityOn,
    InterestSimple, InterestCompound,
    LoanPayment,
    TipAmount, TipTotal,
    DiscountApply, DiscountSaved,
    RoiPercent,
    MoneyFormat,
    BearingBetween,
    TriangleHypotenuse, TriangleHeron, TriangleIsRight,
    CircleCircumference, CircleDiameter,
    RectanglePerimeter, RectangleDiagonal,
    SphereSurface,
    CylinderVolume, CylinderSurface,
    ConeVolume, ConeSurface,
    WeekdayOf,
    MonthName, MonthDays,
    LeapYear,
    AgeYears,
    SeasonOf,
    GradeLetter,
    LogicXor, LogicImplies, LogicNand, LogicNor,
    YesnoOf,
    ScientificNotation,
    FractionToDecimal, FractionSimplify,
    HeartrateMax, HeartrateZone,

    // ---- batch E: hashing, validation, randomness, ids, utilities ----
    FnvHash, Djb2Hash, SdbmHash, AdlerValue,
    Ipv4Valid, MacValid, HexcolorValid, WeburlValid,
    DiceRoll, DiceMany,
    CoinFlip,
    PickBetween, PickChance,
    TokenHex,
    PasswordMake,
    NanoidMake,
    OtpCode,
    LoremWords,
    RandcolorHex,
    FactorCount, FactorSum,
    TotientOf,
    CompareOf,
    ClampintBetween,
    PowSquare, PowCube, 
    CapsFirst,
    SwapcaseApply,
    ConsonantsCount,
    Point3Distance,
    MidpointOf,
    IsqrtOf,
    CycleIndex,
    DigitrootOf,

    // ---- batch F: advanced geometry, finance, weather, physics ----
    TrapezoidArea,
    EllipseArea, EllipsePerimeter,
    PentagonArea,
    HexagonArea,
    PolygonInteriorAngle, PolygonArea,
    PyramidVolume,
    PrismVolume,
    TorusVolume,
    CuboidVolume, CuboidSurface,
    AnnulusArea,
    SavingsFutureValue,
    DepreciationStraightLine,
    CentsToCents, CentsFromCents,
    MarkupPrice, MarkupMargin,
    BmrMen, BmrWomen,
    WindChill,
    HeatIndex,
    DewpointOf,
    QuadraticDiscriminant, QuadraticRoot1, QuadraticRoot2,
    MotionSpeed, MotionTime, MotionDistance,
    AprToMonthly, AprToAnnual,

    // ---- module "grid": fast contiguous float arrays (the array engine) ----
    GridRange, GridZeros, GridFill, GridOf, GridReadBytes,
    GridRelu, GridSoftmax, GridArgmaxAxis, GridArgminAxis, GridSave, GridLoad, GridReadImage,
    GridSize, GridGet, GridSet, GridFree, GridToList,
    GridAdd, GridSub, GridMul, GridDiv, GridScale, GridOffset,
    GridSubScalar, GridScalarSub, GridDivScalar, GridScalarDiv,
    GridSqrt, GridSquare, GridAbs,
    GridSum, GridMean, GridMax, GridMin, GridDot, GridSumSquares, GridNorm,
    /// the fused element-wise kernel (compiler-generated from a grid expression)
    GridEval,
    GridMatmul,
    /// GPU backend switch: nungw.gpu(on) returns whether the GPU is active now
    GridGpu,
    /// move a nungw to / from GPU-resident memory
    GridToGpu, GridToCpu,
    /// transposed matmuls that avoid materializing a transpose: A^T*B and A*B^T
    GridMatmulTA, GridMatmulTB,
    // more element-wise maths on a nungw (unary: nungw -> nungw)
    GridExp, GridExp2, GridExpm1,
    GridLog, GridLog2, GridLog10, GridLog1p,
    GridSin, GridCos, GridTan, GridAsin, GridAcos, GridAtan,
    GridSinh, GridCosh, GridTanh, GridAsinh, GridAcosh, GridAtanh,
    GridFloor, GridCeil, GridRound, GridTrunc,
    GridSign, GridCbrt, GridRecip, GridNeg, GridDegrees, GridRadians,
    // more element-wise maths (binary: two nungw -> nungw)
    GridPow, GridAtan2, GridHypot, GridMod, GridMaximum, GridMinimum,
    // more statistics (reduce a nungw -> a number)
    GridProd, GridVar, GridStd, GridMedian, GridArgmax, GridArgmin, GridPtp,
    // FFT on a nungw (complex = interleaved [re, im, re, im, ...])
    GridFft, GridIfft, GridCabs,
    // linear algebra on a flat row-major matrix (dimensions passed in)
    GridSolve, GridInv, GridDet, GridTranspose,
    // N-dimensional shape
    GridShape, GridNdim, GridReshape,
    // reductions along one axis, and N-d element access
    GridSumAxis, GridMeanAxis, GridMaxAxis, GridMinAxis, GridProdAxis, GridAt,
    // random, identity, scans, sorting, clip, concatenate, select
    GridRand, GridRandn, GridEye,
    GridCumsum, GridCumprod, GridSort, GridArgsort,
    GridClip, GridConcat, GridWhere,
    // N-d concatenation / slicing, and heavier linear algebra
    GridConcatAxis, GridSlice, GridRows,
    GridEigvalsSym, GridEigvecsSym, GridSingularValues, GridSvdU, GridSvdV, GridLstsq,
    // module "counter" (tallies)
    CounterItems,
    CounterChars,
    CounterWords,
    // module "web" (more requests)
    WebPost,
    WebStatus,
    WebDownload,
    // module "data" (more JSON)
    DataPretty,
    DataType,
    // module "text" (more regex)
    TextSplit,
    TextCount,
    TextGroup,
    // module "chart" (plots to SVG files, like matplotlib savefig)
    ChartLine,
    ChartBars,
    ChartScatter,
    // module "table" (CSV columns and aggregates, like a light pandas)
    TableHeaders,
    TableColumn,
    TableNumbers,
    TableRows,
    TableMean,
    TableSum,
    // module "iter" (combinatorics over a string's characters)
    IterCombinations,
    IterPermutations,
    IterProduct,
    // module "pick" (random choices over lists)
    PickShuffle,
    PickChoice,
    PickSample,
    // module "clock" (timestamp arithmetic)
    ClockAdd,
    ClockDiff,

    // ======== batch G1: more conversions, maths, strings ========
    
    
    
    GlucMgdlToMmol, GlucMmolToMgdl,
    ScreenPpi, AspectRatio,
    BeaufortFromKmh,
    QuakeEnergy,
    WrapvInto,
    SmoothstepOf,
    StepAt,
    SincOf,
    SigmoidOf,
    ReluOf,
    SoftsignOf,
    GaussPdf,
    ErfOf,
    GammafOf,
    HarmonicNumber,
    GeoseriesSum,
    ArithseriesSum,
    ModuloWrap, ModuloFloordiv,
    Hypot3Of,
    FracPart, FracWhole,
    ReciprocalOf,
    PreciseLog1p, PreciseExpm1,
    RotstrLeft, RotstrRight,
    ZfillOf,
    NospacesOf,
    DigitsonlyOf,
    LettersonlyOf,
    DisemvowelOf,
    ScreamingOf,
    DotcaseOf,
    PathcaseOf,
    SentencecaseOf,
    DedupChars,
    ExpandtabsOf,
    Rot5Digits,
    HammingDistance,
    LevenshteinDistance,
    SoundexOf,
    SyllablesCount,
    AvgwordAverage,
    ReadtimeMinutes,

    // ======== batch G2: physics, finance, health, geometry ========
    KinVfinal, KinDistance,
    ProjRange, ProjMaxHeight, ProjFlightTime,
    PendPeriod,
    SpringPeriod, SpringForce,
    LensFocal, LensDiopter,
    ResSeries, ResParallel,
    CapSeries, CapParallel,
    BuoyForce,
    SpecGravity,
    ThermoEnergy,
    EfficiencyPercent,
    WorkJoules,
    MomentOf,
    ImpulseOf,
    DopplerObserved,
    EscapeVelocity,
    OrbitPeriod,
    RedshiftZ,
    LorentzFactor,
    HalflifeRemaining,
    DecayAmount,
    GrowthAmount,
    Rule72Years,
    AnnuityPv,
    BreakevenUnits,
    ProfitAmount, ProfitMargin,
    CommissionOf,
    WageWeekly, WageOvertime,
    InflationAdjust,
    IdealweightForHeight,
    TdeeFromBmr,
    WaterDaily,
    DosageByWeight,
    GforceTurn,
    GearRatio,
    AutonomyDistance,
    EmissionsFromKm,
    SolarWatts,
    BatteryRuntime,
    LedResistor,
    FreefallVelocity, FreefallDistance,
    TetraVolume, TetraSurface,
    OctaVolume,
    ParallelogramArea,
    RhombusArea,
    SectorArea, SectorArc,
    EllipsoidVolume,
    NgonPerimeter, NgonApothem,
    FrustumVolume,
    InclinePctToDeg, InclineDegToPct,

    // ======== batch G3: sequences, checks, formatting, misc ========
    ApproxEqual,
    ProportionSolve,
    MeansOf2, MeansGeometric2, MeansHarmonic2,
    BankersRound,
    PluralOf,
    AbbreviateNumber,
    GpaFromPercent,
    CurveGrade,
    ZscoreOf,
    MinmaxnormOf,
    Clamp01Of,
    CerpOf,
    NibbleHigh, NibbleLow,
    ByteopsHigh, ByteopsLow,
    EndianSwap16, EndianSwap32,
    Nextpow2Of,
    Ispow2Of,
    AlignUp, AlignDown,
    GraycodeEncode, GraycodeDecode,
    EanCheckDigit,
    CardtypeOf,
    HumidexOf,
    PhFromConcentration, PhConcentration,
    SoundAdd,
    NoteFrequency, NoteCents,
    ProbAnd, ProbOr, ProbInvert,
    OddsToProb, OddsFromProb,
    CollatzmaxPeak,
    HappyIs,
    AliquotIsAbundant, AliquotIsDeficient, 
    PolygonalNumber,
    PronicNumber,
    PentagonalNumber,
    HexagonalNumber,
    StarNumber,
    LucasNumber,
    TribonacciNumber,
    PadovanNumber,
    PrimorialOf,
    PrimecountBelow,
    PrevprimeBefore,
    CoprimeAre,
    AmicableAre,
    MultiGcd3, MultiLcm3,
    A1z26Encode, A1z26Decode,
    RevbitsOf,
    LuminanceOf,
    ContrastRatio,
    SplitbillPerPerson,
    ElapsedPercent,

    // ======== batch H1: easing, advanced trig, more conversions ========
    EaseInQuad, EaseOutQuad, EaseInOutQuad, EaseInCubic, EaseOutCubic, EaseInOutCubic,
    EaseInQuart, EaseOutQuart, EaseInOutQuart, EaseInQuint, EaseOutQuint, EaseInOutQuint,
    EaseInSine, EaseOutSine, EaseInOutSine, EaseInExpo, EaseOutExpo, EaseInOutExpo,
    EaseInCirc, EaseOutCirc, EaseInOutCirc, EaseInBack, EaseOutBack, EaseInOutBack,
    EaseInElastic, EaseOutElastic, EaseInOutElastic, EaseInBounce, EaseOutBounce, EaseInOutBounce,
    TrigHaversin, TrigVersin, TrigCoversin, TrigExsec, TrigExcosec, TrigCrd,
    SpecialStirling, SpecialLogit, SpecialSoftplus, SpecialGudermann,
    PolarX, PolarY, PolarR, PolarAngle,
    TransformRotX, TransformRotY,
    
    

    // ======== batch H2: chemistry, electronics, finance, health, science ========
    ChemMolarity, ChemMoles, ChemMass, ChemDilution, ChemPoh, ChemPercentYield, ChemGasPressure, ChemDensity, ChemAtoms, ChemMolesFromAtoms,
    ElecPower, ElecEnergy, ElecChargeCap, ElecInductorEnergy, ElecRcTime, ElecReactanceC, ElecReactanceL, ElecResonance,
    Fin2Cagr, Fin2Pv, Fin2Fv, Fin2EffectiveRate, Fin2RealReturn, Fin2DebtRatio, Fin2CurrentRatio, Fin2Roe, Fin2Eps, Fin2PeRatio,
    H2Bsa, H2WaistHip, H2TargetHr, H2CaloriesWalk, H2CaloriesRun, H2Vo2max,
    MusicSemitonesBetween, MusicTranspose, MusicBpmToHz, MusicHzToBpm, MusicCentsToRatio, MusicRatioToCents,
    SpaceGravForce, SpaceSchwarzschild, SpaceOrbitalVel, SpaceSurfaceGravity,
    OpticsMagnification, OpticsFocalRadius, OpticsLensPower, OpticsSnell,
    Prob2Binomial, Prob2Poisson, Prob2NormalCdf, Prob2NormalPdf,
    RpgDamage, RpgXpForLevel, RpgLevelFromXp, RpgCrit, RpgHitChance,
    Phys2EnergyMass, Phys2PhotonEnergy, Phys2DeBroglie, Phys2Coulomb,
    Stats2Cv, Stats2Se, Stats2Margin,
    MapMercatorY, MapTileX, MapTileY,
    Date2DayOfYear, Date2Zeller, Date2DaysInYear,
    Wave2Angular, Wave2Period, Wave2Frequency,
    LightTimeToTravel, 
    Sound2DistFromDelay, Sound2TimeForDist,

    // module "model" (3D models)
    ModelLoad,
    ModelNew,
    ModelTriangle,
    ModelDraw,
    ModelColor,
    ModelTriangles,
    ModelWidth,
    ModelHeight,
    ModelDepth,
    ModelCenter,

    // module "db" (SQLite databases)
    DbOpen,
    DbRun,
    DbValue,
    DbQuery,
    DbClose,
    // module "serve" (HTTP server)
    ServeStart,
    ServeWait,
    ServeReply,
    ServeStop,
    ServeReplyAs,
    ServeFile,
    // module "proc" (background processes, OS-level concurrency)
    ProcStart,
    ProcDone,
    ProcWait,
    ProcKill,
    // module "gtq" (immediate-mode GUI widgets, inspired by Qt)
    GtqPanel,
    GtqLabel,
    GtqButton,
    GtqCheckbox,
    GtqSlider,
    GtqRadio,
    GtqToggle,
    GtqProgress,
    GtqSeparator,
    GtqGroupbox,
    GtqSpinbox,
    GtqSelector,
    GtqTextbox,
    GtqPassword,
    GtqTextarea,
    GtqListbox,
    GtqTable,
    GtqActivated,
    GtqMenubar,
    GtqContextMenu,
    GtqOpenFile,
    GtqSaveFile,
    GtqChooseFolder,
    GtqChooseColor,
    GtqColumn,
    GtqRow,
    GtqColumnX,
    GtqColumnW,
    GtqFormText,
    GtqFormPassword,
    GtqWindow,
    GtqUse,
    GtqIsOpen,
    GtqClose,
    GtqSubmitted,
    GtqTheme,
    GtqThemeColor,
    Screenshot,
    GtqVslider,
    GtqHovered,
    GtqClicked,
    // gtq batch G: pure colour helpers
    GtqLighten, GtqDarken, GtqMix, GtqGrayscale, GtqInvert, GtqComplement, GtqTint, GtqShade,
    GtqContrastColor, GtqFromRgb, GtqFromHsl, GtqHueShift, GtqSaturate, GtqDesaturate,
    GtqWithRed, GtqWithGreen, GtqWithBlue, GtqBrighten, GtqDim, GtqMute,
    GtqRedOf, GtqGreenOf, GtqBlueOf, GtqLuminanceOf, GtqIsDark,
    // gtq batch G: pure layout helpers
    GtqRowX, GtqColY, GtqGridX, GtqGridY, GtqCenterX, GtqCenterY, GtqRightX, GtqBottomY,
    GtqFitW, GtqFitH, GtqAspectW, GtqAspectH, GtqLerpPos, GtqRemap, GtqSnap, GtqGolden,
    GtqPadIn, GtqInsetW, GtqDistribute, GtqSpanEnd, GtqScaleAt, GtqWrapIndex, GtqClampPos, GtqCellX, GtqCellY,
    // gtq batch G: vector icons
    GtqIcon,
    GtqIcCheck, GtqIcClose, GtqIcPlus, GtqIcMinus, GtqIcUp, GtqIcDown, GtqIcLeft, GtqIcRight,
    GtqIcChevronUp, GtqIcChevronDown, GtqIcChevronLeft, GtqIcChevronRight,
    GtqIcMenu, GtqIcKebab, GtqIcGear, GtqIcHome, GtqIcSearch, GtqIcHeart, GtqIcStar, GtqIcUser,
    GtqIcBell, GtqIcMail, GtqIcTrash, GtqIcPencil, GtqIcSave, GtqIcFolder, GtqIcFile,
    GtqIcPlay, GtqIcPause, GtqIcStop, GtqIcNext, GtqIcPrev, GtqIcVolume, GtqIcMute,
    GtqIcWifi, GtqIcBattery, GtqIcLock, GtqIcUnlock, GtqIcEye, GtqIcEyeOff,
    GtqIcCalendar, GtqIcClock, GtqIcPin, GtqIcTag, GtqIcFlag, GtqIcBookmark,
    GtqIcDownload, GtqIcUpload, GtqIcRefresh,
    // gtq batch G: more widgets (display)
    GtqCard, GtqCardHeader, GtqBadge, GtqChip, GtqPill, GtqAvatar, GtqStatusDot, GtqVdivider,
    GtqTooltip, GtqToast, GtqGauge, GtqMeter, GtqSpinner, GtqTitlebar, GtqStatusbar, GtqToolbar,
    GtqBreadcrumb, GtqKbd, GtqProgressRing, GtqSkeleton, GtqImagePlaceholder, GtqRibbon, GtqNote, GtqBar,
    // gtq batch G: more widgets (interactive)
    GtqIconButton, GtqLink, GtqSwitch, GtqStepper, GtqSegmented, GtqTabs, GtqNumberbox, GtqListItem,
    GtqMenuItem, GtqAccordion, GtqRating, GtqColorSwatch, GtqChipClose, GtqFab, GtqPagination,
    GtqButtonPrimary, GtqButtonGhost, GtqKnob, GtqScrollbarV, GtqDropdown, GtqCheckboxCard,
    GtqToggleIcon, GtqTextButton, GtqSliderMini, GtqStepperF, GtqCloseButton,
    // module "net" (rich HTTP client) and unicode-aware string ops
    NetRequest, NetSend, NetStatus, NetHeader, NetOk, NetHost, NetPath, NetQuery,
    UnicodeUpper, UnicodeLower, UnicodeReverse, UnicodeTrim,
    UnicodeIsLetter, UnicodeIsDigit, UnicodeIsSpace, UnicodeIsUpper,
    // module "gwgame" (2D game toolkit)
    GwgAabb, GwgHitCircle, GwgPointIn, GwgDistance, GwgDirection, GwgMoveToward, GwgWrap,
    GwgLerp, GwgVx, GwgVy, GwgOverlap, GwgSign, GwgSnap, GwgCell, GwgBounce, GwgClampf,
    GwgAngleDiff, GwgReached, GwgAxis, GwgKey, GwgSprite, GwgTile,
    // module "grad" (reverse-mode automatic differentiation)
    GradVar, GradConst, GradAdd, GradSub, GradMul, GradDiv, GradNeg, GradPow,
    GradExp, GradLn, GradSin, GradCos, GradTanh, GradSigmoid, GradRelu,
    GradValue, GradBackward, GradGrad, GradReset, GradCount,
    // module "gwframe" (numeric dataframe, pandas-like)
    FrameNew, FrameFromCsv, FrameRows, FrameCols, FrameColname, FrameGet,
    FrameSum, FrameMean, FrameMin, FrameMax, FrameStd,
    FrameFilter, FrameSort, FrameHead, FrameGroupSum, FrameGroupMean,
    FrameToCsv, FrameShow, FrameFree,
    // module "gwsim" (2D physics)
    SimReset, SimBody, SimFix, SimGravity, SimBounds, SimPush, SimSetVel, SimSetPos,
    SimStep, SimX, SimY, SimVx, SimVy, SimCount, SimCollide,
    // module "synth" (audio synthesis / DSP)
    SynthRate, SynthBuffer, SynthTone, SynthSilence, SynthGain, SynthMix, SynthConcat,
    SynthFade, SynthLowpass, SynthHighpass, SynthNormalize, SynthLength, SynthDuration,
    SynthPeak, SynthRms, SynthDominant, SynthSaveWav, SynthLoadWav, SynthPlay, SynthFree,
    // module "symbol" (symbolic mathematics)
    SymVar, SymConst, SymAdd, SymSub, SymMul, SymDiv, SymPow, SymNeg,
    SymSin, SymCos, SymExp, SymLn, SymDiff, SymSimplify, SymEval, SymText, SymReset,
    // module "ai" (chat with an OpenAI-compatible API: Groq, OpenRouter, OpenAI, or a local Ollama)
    AiUseGroq, AiUseOpenRouter, AiUseOpenAI, AiUseOllama, AiEndpoint, AiKey, AiModel,
    AiSystem, AiTemperature, AiAsk, AiSay, AiReset,
    AiMaxTokens, AiTopP, AiSeed, AiStop, AiTimeout,
    AiAddSystem, AiAddUser, AiAddAssistant, AiHistory, AiLast, AiTokens,
    AiJson, AiEmbed, AiModels,
    // module "task" (cooperative green-thread scheduler, handled by the VM)
    TaskSpawn, TaskYield, TaskAwait, TaskDone, TaskId, TaskCount,
    TaskChannel, TaskSend, TaskRecv, TaskHas, TaskMap, TaskWorkers,
    // ======== batch M: 615 modules to reach 1000 ========
    
    
    
    
    
    
    
    
    
    
    
    
    
    
    
    
    
    
    
    
    
    
    
    
    
    
    
    
    
    
    
    
    
    
    
    
    
    
    
    
    
    
    
    
    
    
    
    
    // units of measure and named constants
    UnitsConvert,
    UnitsKind,
    UnitsList,
    ConstantsValue,
    ConstantsList,
}

use Builtin::*;

/// How a built-in is typed: a fixed list of parameters, or a rule in
/// `library::check` (for those that accept several types).
enum Sig {
    Fixed(&'static [BaseType], Option<BaseType>),
    Flexible { function: bool },
}

const R: BaseType = Real;
const S: BaseType = Str;
const I: BaseType = Int;

#[rustfmt::skip]
const TABLE: &[(Builtin, &str, Sig)] = &[
    (Window, "window", Sig::Fixed(&[I, I, S], None)),
    (Open, "open", Sig::Fixed(&[], Some(Bool))),
    (Show, "show", Sig::Fixed(&[], None)),
    (Clear, "clear", Sig::Fixed(&[S], None)),
    (Rect, "rect", Sig::Fixed(&[R, R, R, R, S], None)),
    (Circle, "circle", Sig::Fixed(&[R, R, R, S], None)),
    (Line, "line", Sig::Fixed(&[R, R, R, R, S], None)),
    (Text, "text", Sig::Fixed(&[R, R, S, S], None)),
    (Key, "key", Sig::Fixed(&[S], Some(Bool))),
    (MouseX, "mouse_x", Sig::Fixed(&[], Some(Int))),
    (MouseY, "mouse_y", Sig::Fixed(&[], Some(Int))),
    (Click, "click", Sig::Fixed(&[], Some(Bool))),
    (Message, "message", Sig::Fixed(&[S], None)),
    (Confirm, "confirm", Sig::Fixed(&[S], Some(Bool))),
    (Ask, "ask", Sig::Fixed(&[S], Some(Str))),
    (Rgb, "rgb", Sig::Fixed(&[I, I, I], Some(Str))),
    // random(1, 6) an int, random(0, 2.5) a float, random() a float from 0 to 1
    (Random, "random", Sig::Flexible { function: true }),
    (Time, "time", Sig::Fixed(&[], Some(Real))),
    (Camera, "camera", Sig::Fixed(&[R, R, R, R, R], None)),
    (Rotate, "rotate", Sig::Fixed(&[R, R, R], None)),
    (Cube, "cube", Sig::Fixed(&[R, R, R, R, S], None)),
    (Box3, "box", Sig::Fixed(&[R, R, R, R, R, R, S], None)),
    (Sphere, "sphere", Sig::Fixed(&[R, R, R, R, S], None)),
    (Triangle3, "triangle3d", Sig::Fixed(&[R, R, R, R, R, R, R, R, R, S], None)),
    (Gpu3d, "gpu3d", Sig::Fixed(&[Bool], None)),
    (Gpu3dActive, "gpu3d_active", Sig::Fixed(&[], Some(Bool))),
    (Sin, "sin", Sig::Fixed(&[R], Some(Real))),
    (Cos, "cos", Sig::Fixed(&[R], Some(Real))),
    (Sqrt, "sqrt", Sig::Fixed(&[R], Some(Real))),
    (Round, "round", Sig::Fixed(&[R], Some(Int))),
    (Font, "font", Sig::Fixed(&[S, I], None)),
    (TextWidth, "text_width", Sig::Fixed(&[S], Some(Int))),
    (ToInt, "to_int", Sig::Flexible { function: true }),
    (ToFloat, "to_float", Sig::Flexible { function: true }),
    (ToText, "to_text", Sig::Flexible { function: true }),
    (Format, "format", Sig::Flexible { function: true }),
    (EnumText, "__enum_text", Sig::Flexible { function: true }),
    // a == b on two objects: the same object? (written by the checker)
    (Same, "__same", Sig::Flexible { function: true }),
    (Char, "char", Sig::Fixed(&[I], Some(Str))),
    (Code, "code", Sig::Fixed(&[S], Some(Int))),
    (ToHex, "to_hex", Sig::Fixed(&[I], Some(Str))),
    (ToBinary, "to_binary", Sig::Fixed(&[I], Some(Str))),
    (Absolute, "absolute", Sig::Flexible { function: true }),
    (Minimum, "minimum", Sig::Flexible { function: true }),
    (Maximum, "maximum", Sig::Flexible { function: true }),
    (Power, "power", Sig::Fixed(&[R, R], Some(Real))),
    (Floor, "floor", Sig::Fixed(&[R], Some(Int))),
    (Ceiling, "ceiling", Sig::Fixed(&[R], Some(Int))),
    (Truncate, "truncate", Sig::Fixed(&[R], Some(Int))),
    (RoundTo, "round_to", Sig::Fixed(&[R, I], Some(Real))),
    (Exponential, "exponential", Sig::Fixed(&[R], Some(Real))),
    (Logarithm, "logarithm", Sig::Flexible { function: true }),
    (Tan, "tan", Sig::Fixed(&[R], Some(Real))),
    (Arcsin, "arcsin", Sig::Fixed(&[R], Some(Real))),
    (Arccos, "arccos", Sig::Fixed(&[R], Some(Real))),
    (Arctan, "arctan", Sig::Fixed(&[R], Some(Real))),
    (Arctan2, "arctan2", Sig::Fixed(&[R, R], Some(Real))),
    (Pi, "pi", Sig::Fixed(&[], Some(Real))),
    (RandomFloat, "random_float", Sig::Fixed(&[], Some(Real))),
    (Uppercase, "uppercase", Sig::Fixed(&[S], Some(Str))),
    (Lowercase, "lowercase", Sig::Fixed(&[S], Some(Str))),
    (Trim, "trim", Sig::Fixed(&[S], Some(Str))),
    (Find, "find", Sig::Fixed(&[S, S], Some(Int))),
    (Count, "count", Sig::Fixed(&[S, S], Some(Int))),
    (Replace, "replace", Sig::Fixed(&[S, S, S], Some(Str))),
    (Split, "split", Sig::Flexible { function: true }),
    (Join, "join", Sig::Flexible { function: true }),
    (StartsWith, "starts_with", Sig::Fixed(&[S, S], Some(Bool))),
    (EndsWith, "ends_with", Sig::Fixed(&[S, S], Some(Bool))),
    (Substring, "substring", Sig::Fixed(&[S, I, I], Some(Str))),
    (Contains, "contains", Sig::Flexible { function: true }),
    (Sum, "sum", Sig::Flexible { function: true }),
    (IndexOf, "index_of", Sig::Flexible { function: true }),
    (Sort, "sort", Sig::Flexible { function: false }),
    (Reverse, "reverse", Sig::Flexible { function: false }),
    (Insert, "insert", Sig::Flexible { function: false }),
    (TakeLast, "take_last", Sig::Flexible { function: true }),
    (ClearList, "clear_list", Sig::Flexible { function: false }),
    (Add, "add", Sig::Flexible { function: false }),
    (Discard, "discard", Sig::Flexible { function: false }),
    (ToList, "to_list", Sig::Flexible { function: true }),
    (HasKey, "has_key", Sig::Flexible { function: true }),
    (Get, "get", Sig::Flexible { function: true }),
    (RemoveKey, "remove_key", Sig::Flexible { function: false }),
    (Keys, "keys", Sig::Flexible { function: true }),
    (Values, "values", Sig::Flexible { function: true }),
    (ReadFile, "read_file", Sig::Fixed(&[S], Some(Str))),
    (Expect, "expect", Sig::Flexible { function: false }),
    (ExpectEqual, "expect_equal", Sig::Flexible { function: false }),
    (ReadLines, "read_lines", Sig::Flexible { function: true }),
    (WriteFile, "write_file", Sig::Fixed(&[S, S], None)),
    (AppendFile, "append_file", Sig::Fixed(&[S, S], None)),
    (FileExists, "file_exists", Sig::Fixed(&[S], Some(Bool))),
    (Wait, "wait", Sig::Fixed(&[I], None)),
    (Today, "today", Sig::Fixed(&[], Some(Str))),
    (Now, "now", Sig::Fixed(&[], Some(Str))),
    (Stop, "stop", Sig::Fixed(&[], None)),
    (TextMatches, "text.matches", Sig::Fixed(&[S, S], Some(Bool))),
    (TextFind, "text.find", Sig::Fixed(&[S, S], Some(Str))),
    (TextReplaceAll, "text.replace_all", Sig::Fixed(&[S, S, S], Some(Str))),
    (TextAll, "text.all", Sig::Flexible { function: true }),
    (HashSha256, "hash.sha256", Sig::Fixed(&[S], Some(Str))),
    (HashSha512, "hash.sha512", Sig::Fixed(&[S], Some(Str))),
    (WebGet, "web.get", Sig::Fixed(&[S], Some(Str))),
    (DataText, "data.text", Sig::Fixed(&[S, S], Some(Str))),
    (DataNumber, "data.number", Sig::Fixed(&[S, S], Some(Real))),
    (DataFlag, "data.flag", Sig::Fixed(&[S, S], Some(Bool))),
    (DataHas, "data.has", Sig::Fixed(&[S, S], Some(Bool))),
    (DataSize, "data.size", Sig::Fixed(&[S, S], Some(Int))),
    (DataKeys, "data.keys", Sig::Flexible { function: true }),
    (DataToJson, "data.to_json", Sig::Flexible { function: true }),
    (ClockStamp, "clock.stamp", Sig::Fixed(&[], Some(Int))),
    (ClockFormat, "clock.format", Sig::Fixed(&[I, S], Some(Str))),
    (ClockParse, "clock.parse", Sig::Fixed(&[S, S], Some(Int))),
    (EncodeBase64, "encode.base64", Sig::Fixed(&[S], Some(Str))),
    (EncodeFromBase64, "encode.from_base64", Sig::Fixed(&[S], Some(Str))),
    (ShellRun, "shell.run", Sig::Fixed(&[S], Some(Str))),
    (UiOpen, "ui.open", Sig::Fixed(&[S], None)),
    (UiApp, "ui.app", Sig::Fixed(&[S], None)),
    (UiServe, "ui.serve", Sig::Fixed(&[S, I], None)),
    (FfiOpen, "ffi.open", Sig::Flexible { function: true }),
    (FfiInt, "ffi.int", Sig::Flexible { function: true }),
    (FfiInt32, "ffi.int32", Sig::Flexible { function: true }),
    (FfiReal, "ffi.real", Sig::Flexible { function: true }),
    (FfiCstr, "ffi.cstr", Sig::Fixed(&[S], Some(Int))),
    (FfiRead, "ffi.read", Sig::Fixed(&[I], Some(Str))),
    (FfiBuffer, "ffi.buffer", Sig::Flexible { function: true }),
    (FfiCallInt, "ffi.call_int", Sig::Flexible { function: true }),
    (FfiCallReal, "ffi.call_real", Sig::Flexible { function: true }),
    (FfiAlloc, "ffi.alloc", Sig::Fixed(&[I], Some(Int))),
    (FfiPokeInt, "ffi.poke_int", Sig::Fixed(&[I, I, I], None)),
    (FfiPokeI32, "ffi.poke_i32", Sig::Fixed(&[I, I, I], None)),
    (FfiPokeReal, "ffi.poke_real", Sig::Fixed(&[I, I, R], None)),
    (FfiPeekInt, "ffi.peek_int", Sig::Fixed(&[I, I], Some(Int))),
    (FfiPeekI32, "ffi.peek_i32", Sig::Fixed(&[I, I], Some(Int))),
    (FfiPeekReal, "ffi.peek_real", Sig::Fixed(&[I, I], Some(Real))),
    (PyVersion, "pylib.version", Sig::Fixed(&[], Some(Str))),
    (PyModule, "pylib.module", Sig::Fixed(&[S], Some(Int))),
    (PyEval, "pylib.eval", Sig::Fixed(&[S], Some(Int))),
    (PyRun, "pylib.run", Sig::Fixed(&[S], None)),
    (PyGet, "pylib.get", Sig::Fixed(&[I, S], Some(Int))),
    (PySet, "pylib.set", Sig::Fixed(&[I, S, I], None)),
    (PyShare, "pylib.share", Sig::Fixed(&[S, I], None)),
    (PyCall, "pylib.call", Sig::Flexible { function: true }),
    (PyMethod, "pylib.method", Sig::Flexible { function: true }),
    (PyCallWith, "pylib.call_with", Sig::Flexible { function: true }),
    (PyMethodWith, "pylib.method_with", Sig::Flexible { function: true }),
    (PyValue, "pylib.value", Sig::Flexible { function: true }),
    (PyItem, "pylib.item", Sig::Flexible { function: true }),
    (PyLen, "pylib.len", Sig::Fixed(&[I], Some(Int))),
    (PyIsNone, "pylib.is_none", Sig::Fixed(&[I], Some(Bool))),
    (PyToInt, "pylib.to_int", Sig::Fixed(&[I], Some(Int))),
    (PyToReal, "pylib.to_float", Sig::Fixed(&[I], Some(Real))),
    (PyToText, "pylib.to_text", Sig::Fixed(&[I], Some(Str))),
    (PyToBool, "pylib.to_bool", Sig::Fixed(&[I], Some(Bool))),
    (PyToInts, "pylib.to_ints", Sig::Flexible { function: true }),
    (PyToReals, "pylib.to_floats", Sig::Flexible { function: true }),
    (PyToTexts, "pylib.to_texts", Sig::Flexible { function: true }),
    (PyToNungw, "pylib.to_nungw", Sig::Flexible { function: true }),
    (PyFree, "pylib.free", Sig::Fixed(&[I], None)),
    // internal: what `random.randint(1, 100)` becomes after `import pylib.random`
    (PyPathCall, "pylib.__pcall", Sig::Flexible { function: true }),
    // internal: the same with values given by name (k = 2); the names come as "k,n"
    (PyPathCallNamed, "pylib.__pcallk", Sig::Flexible { function: true }),
    (PyCallNamed, "pylib.__callk", Sig::Flexible { function: true }),
    (PyMethodNamed, "pylib.__methodk", Sig::Flexible { function: true }),
    (PyPathGet, "pylib.__pget", Sig::Fixed(&[S, S], Some(Int))),
    (MathGcd, "math.gcd", Sig::Fixed(&[I, I], Some(Int))),
    (MathLcm, "math.lcm", Sig::Fixed(&[I, I], Some(Int))),
    (MathFactorial, "math.factorial", Sig::Fixed(&[I], Some(Int))),
    (MathIsPrime, "math.is_prime", Sig::Fixed(&[I], Some(Bool))),
    (MathSign, "math.sign", Sig::Fixed(&[R], Some(Int))),
    (MathHypot, "math.hypot", Sig::Fixed(&[R, R], Some(Real))),
    (MathClamp, "math.clamp", Sig::Fixed(&[R, R, R], Some(Real))),
    (MathCbrt, "math.cbrt", Sig::Fixed(&[R], Some(Real))),
    (BitsAnd, "bits.and", Sig::Fixed(&[I, I], Some(Int))),
    (BitsOr, "bits.or", Sig::Fixed(&[I, I], Some(Int))),
    (BitsXor, "bits.xor", Sig::Fixed(&[I, I], Some(Int))),
    (BitsNot, "bits.not", Sig::Fixed(&[I], Some(Int))),
    (BitsLeft, "bits.left", Sig::Fixed(&[I, I], Some(Int))),
    (BitsRight, "bits.right", Sig::Fixed(&[I, I], Some(Int))),
    (BitsOnes, "bits.ones", Sig::Fixed(&[I], Some(Int))),
    (BaseTo, "numbers.to_base", Sig::Fixed(&[I, I], Some(Str))),
    (BaseFrom, "numbers.from_base", Sig::Fixed(&[S, I], Some(Int))),
    (RomanTo, "numbers.to_roman", Sig::Fixed(&[I], Some(Str))),
    (RomanFrom, "numbers.from_roman", Sig::Fixed(&[S], Some(Int))),
    (AngleToRadians, "math.radians", Sig::Fixed(&[R], Some(Real))),
    (AngleToDegrees, "math.degrees", Sig::Fixed(&[R], Some(Real))),
    (AngleNormalize, "math.normalize_angle", Sig::Fixed(&[R], Some(Real))),
    (PercentOf, "math.percent_of", Sig::Fixed(&[R, R], Some(Real))),
    (PercentChange, "math.percent_change", Sig::Fixed(&[R, R], Some(Real))),
    (GeomCircleArea, "geom.circle_area", Sig::Fixed(&[R], Some(Real))),
    (GeomRectArea, "geom.rect_area", Sig::Fixed(&[R, R], Some(Real))),
    (GeomTriangleArea, "geom.triangle_area", Sig::Fixed(&[R, R], Some(Real))),
    (GeomSphereVolume, "geom.sphere_volume", Sig::Fixed(&[R], Some(Real))),
    (GeomCubeVolume, "geom.cube_volume", Sig::Fixed(&[R], Some(Real))),
    (SizeHuman, "str.human_size", Sig::Fixed(&[I], Some(Str))),
    (DurationHuman, "clock.human", Sig::Fixed(&[I], Some(Str))),
    (GeoDistance, "geo.distance", Sig::Fixed(&[R, R, R, R], Some(Real))),
    (OrdinalOf, "numbers.ordinal", Sig::Fixed(&[I], Some(Str))),
    (FibAt, "numbers.fibonacci", Sig::Fixed(&[I], Some(Int))),
    (PrimeNext, "numbers.next_prime", Sig::Fixed(&[I], Some(Int))),
    (PrimeNth, "numbers.nth_prime", Sig::Fixed(&[I], Some(Int))),
    (StrRepeat, "str.repeat", Sig::Fixed(&[S, I], Some(Str))),
    (StrReverse, "str.reverse", Sig::Fixed(&[S], Some(Str))),
    (StrPadLeft, "str.pad_left", Sig::Fixed(&[S, I, S], Some(Str))),
    (StrPadRight, "str.pad_right", Sig::Fixed(&[S, I, S], Some(Str))),
    (StrCenter, "str.center", Sig::Fixed(&[S, I, S], Some(Str))),
    (HexEncode, "encode.hex", Sig::Fixed(&[S], Some(Str))),
    (HexDecode, "encode.from_hex", Sig::Fixed(&[S], Some(Str))),
    (UrlEncode, "encode.url", Sig::Fixed(&[S], Some(Str))),
    (UrlDecode, "encode.from_url", Sig::Fixed(&[S], Some(Str))),
    (CaseTitle, "str.title", Sig::Fixed(&[S], Some(Str))),
    (CaseSnake, "str.snake", Sig::Fixed(&[S], Some(Str))),
    (CaseCamel, "str.camel", Sig::Fixed(&[S], Some(Str))),
    (CaseKebab, "str.kebab", Sig::Fixed(&[S], Some(Str))),
    (SlugMake, "str.slug", Sig::Fixed(&[S], Some(Str))),
    (AsciiIsDigit, "str.is_digit", Sig::Fixed(&[S], Some(Bool))),
    (AsciiIsAlpha, "str.is_alpha", Sig::Fixed(&[S], Some(Bool))),
    (AsciiIsSpace, "str.is_space", Sig::Fixed(&[S], Some(Bool))),
    (AsciiIsUpper, "str.is_upper", Sig::Fixed(&[S], Some(Bool))),
    (AsciiIsLower, "str.is_lower", Sig::Fixed(&[S], Some(Bool))),
    (MorseEncode, "encode.morse", Sig::Fixed(&[S], Some(Str))),
    (MorseDecode, "encode.from_morse", Sig::Fixed(&[S], Some(Str))),
    (CaesarEncode, "encode.caesar", Sig::Fixed(&[S, I], Some(Str))),
    (CaesarDecode, "encode.from_caesar", Sig::Fixed(&[S, I], Some(Str))),
    (Rot13Apply, "encode.rot13", Sig::Fixed(&[S], Some(Str))),
    (NatoEncode, "encode.nato", Sig::Fixed(&[S], Some(Str))),
    (ColorHex, "color.hex", Sig::Fixed(&[I, I, I], Some(Str))),
    (ColorGray, "color.gray", Sig::Fixed(&[I], Some(Str))),
    (ColorInvert, "color.invert", Sig::Fixed(&[S], Some(Str))),
    (ValidEmail, "valid.email", Sig::Fixed(&[S], Some(Bool))),
    (ValidInteger, "valid.integer", Sig::Fixed(&[S], Some(Bool))),
    (ValidNumber, "valid.number", Sig::Fixed(&[S], Some(Bool))),
    (LuhnValid, "valid.luhn", Sig::Fixed(&[S], Some(Bool))),
    (IsbnValid, "valid.isbn", Sig::Fixed(&[S], Some(Bool))),
    (UuidMake, "pick.uuid", Sig::Fixed(&[], Some(Str))),
    (CrcValue, "hash.crc32", Sig::Fixed(&[S], Some(Int))),
    (EnvGet, "env.get", Sig::Fixed(&[S], Some(Str))),
    (EnvHas, "env.has", Sig::Fixed(&[S], Some(Bool))),
    (EnvSet, "env.set", Sig::Fixed(&[S, S], None)),
    (PathJoin, "path.join", Sig::Fixed(&[S, S], Some(Str))),
    (PathName, "path.name", Sig::Fixed(&[S], Some(Str))),
    (PathStem, "path.stem", Sig::Fixed(&[S], Some(Str))),
    (PathExtension, "path.extension", Sig::Fixed(&[S], Some(Str))),
    (PathParent, "path.parent", Sig::Fixed(&[S], Some(Str))),
    (PathIsAbsolute, "path.is_absolute", Sig::Fixed(&[S], Some(Bool))),
    (OsName, "os.name", Sig::Fixed(&[], Some(Str))),
    (OsArch, "os.arch", Sig::Fixed(&[], Some(Str))),
    (OsFamily, "os.family", Sig::Fixed(&[], Some(Str))),
    (DirList, "dir.list", Sig::Flexible { function: true }),
    (DirMake, "dir.make", Sig::Fixed(&[S], None)),
    (DirCurrent, "dir.current", Sig::Fixed(&[], Some(Str))),
    (DirExists, "dir.exists", Sig::Fixed(&[S], Some(Bool))),
    (FileSize, "file.size", Sig::Fixed(&[S], Some(Int))),
    (FileCopy, "file.copy", Sig::Fixed(&[S, S], None)),
    (FileRename, "file.rename", Sig::Fixed(&[S, S], None)),
    (FileModified, "file.modified", Sig::Fixed(&[S], Some(Int))),
    (FileDelete, "file.delete", Sig::Fixed(&[S], None)),
    (TmpPath, "tmp.path", Sig::Fixed(&[], Some(Str))),
    (ArgsCount, "args.count", Sig::Fixed(&[], Some(Int))),
    (ArgsGet, "args.get", Sig::Fixed(&[I], Some(Str))),
    (CsvFields, "csv.fields", Sig::Flexible { function: true }),
    (CsvLine, "csv.line", Sig::Flexible { function: true }),
    (StatsMean, "stats.mean", Sig::Flexible { function: true }),
    (StatsMedian, "stats.median", Sig::Flexible { function: true }),
    (StatsStdev, "stats.stdev", Sig::Flexible { function: true }),
    (TaxAdd, "finance.add_tax", Sig::Fixed(&[R, R], Some(Real))),
    (TaxRemove, "finance.remove_tax", Sig::Fixed(&[R, R], Some(Real))),
    (CompassDirection, "geo.compass", Sig::Fixed(&[R], Some(Str))),

    // ---- batch A: unit conversions (all take one number and return one number) ----
    (GainToDb, "music.gain_to_db", Sig::Fixed(&[R], Some(Real))),
    (DbToGain, "music.db_to_gain", Sig::Fixed(&[R], Some(Real))),
    (BpmToMs, "music.bpm_to_ms", Sig::Fixed(&[R], Some(Real))),
    (MsToBpm, "music.ms_to_bpm", Sig::Fixed(&[R], Some(Real))),

    // ---- batch B: maths ----
    (HyperSinh, "math.sinh", Sig::Fixed(&[R], Some(Real))),
    (HyperCosh, "math.cosh", Sig::Fixed(&[R], Some(Real))),
    (HyperTanh, "math.tanh", Sig::Fixed(&[R], Some(Real))),
    (AhyperAsinh, "math.asinh", Sig::Fixed(&[R], Some(Real))),
    (AhyperAcosh, "math.acosh", Sig::Fixed(&[R], Some(Real))),
    (AhyperAtanh, "math.atanh", Sig::Fixed(&[R], Some(Real))),
    (LogsTwo, "math.log2", Sig::Fixed(&[R], Some(Real))),
    (LogsTen, "math.log10", Sig::Fixed(&[R], Some(Real))),
    (LogsNatural, "math.ln", Sig::Fixed(&[R], Some(Real))),
    (TrigxSec, "math.sec", Sig::Fixed(&[R], Some(Real))),
    (TrigxCsc, "math.csc", Sig::Fixed(&[R], Some(Real))),
    (TrigxCot, "math.cot", Sig::Fixed(&[R], Some(Real))),
    (ChooseCombinations, "numbers.combinations", Sig::Fixed(&[I, I], Some(Int))),
    (ChoosePermutations, "numbers.permutations", Sig::Fixed(&[I, I], Some(Int))),
    (SeqTriangular, "numbers.triangular", Sig::Fixed(&[I], Some(Int))),
    (SeqSquare, "numbers.square_number", Sig::Fixed(&[I], Some(Int))),
    (SeqCube, "numbers.cube_number", Sig::Fixed(&[I], Some(Int))),
    (SeqCatalan, "numbers.catalan", Sig::Fixed(&[I], Some(Int))),
    (SeqTetrahedral, "numbers.tetrahedral", Sig::Fixed(&[I], Some(Int))),
    (ModularPow, "math.mod_pow", Sig::Fixed(&[I, I, I], Some(Int))),
    (LerpBetween, "math.lerp", Sig::Fixed(&[R, R, R], Some(Real))),
    (LerpMapRange, "math.map_range", Sig::Fixed(&[R, R, R, R, R], Some(Real))),
    (RoundingUp, "math.round_up", Sig::Fixed(&[R], Some(Int))),
    (RoundingDown, "math.round_down", Sig::Fixed(&[R], Some(Int))),
    (RoundingHalfUp, "math.round_half_up", Sig::Fixed(&[R], Some(Int))),
    (RoundingToMultiple, "math.round_to_multiple", Sig::Fixed(&[R, R], Some(Real))),
    (Vec2Length, "vec.length", Sig::Fixed(&[R, R], Some(Real))),
    (Vec2Dot, "vec.dot", Sig::Fixed(&[R, R, R, R], Some(Real))),
    (Vec2Angle, "vec.angle", Sig::Fixed(&[R, R], Some(Real))),
    (Vec3Length, "vec.length3", Sig::Fixed(&[R, R, R], Some(Real))),
    (Vec3Dot, "vec.dot3", Sig::Fixed(&[R, R, R, R, R, R], Some(Real))),
    (ComplexAbs, "math.complex_abs", Sig::Fixed(&[R, R], Some(Real))),
    (ComplexArg, "math.complex_arg", Sig::Fixed(&[R, R], Some(Real))),
    (ParityIsEven, "numbers.is_even", Sig::Fixed(&[I], Some(Bool))),
    (ParityIsOdd, "numbers.is_odd", Sig::Fixed(&[I], Some(Bool))),
    (DivisibleBy, "numbers.divisible", Sig::Fixed(&[I, I], Some(Bool))),
    (DigitsSum, "numbers.digit_sum", Sig::Fixed(&[I], Some(Int))),
    (DigitsCount, "numbers.digit_count", Sig::Fixed(&[I], Some(Int))),
    (DigitsReverse, "numbers.reverse_digits", Sig::Fixed(&[I], Some(Int))),
    (CollatzSteps, "numbers.collatz_steps", Sig::Fixed(&[I], Some(Int))),
    (PerfectIs, "numbers.is_perfect", Sig::Fixed(&[I], Some(Bool))),
    (ArmstrongIs, "numbers.is_armstrong", Sig::Fixed(&[I], Some(Bool))),
    (PalindromeText, "str.is_palindrome", Sig::Fixed(&[S], Some(Bool))),
    (PalindromeNumber, "numbers.is_palindrome", Sig::Fixed(&[I], Some(Bool))),
    (RangeContains, "math.in_range", Sig::Fixed(&[R, R, R], Some(Bool))),
    (PointDistance, "vec.distance", Sig::Fixed(&[R, R, R, R], Some(Real))),
    (PointManhattan, "vec.manhattan", Sig::Fixed(&[R, R, R, R], Some(Real))),
    (SlopeBetween, "geom.slope", Sig::Fixed(&[R, R, R, R], Some(Real))),
    (RootSquare, "math.square_root", Sig::Fixed(&[R], Some(Real))),
    (RootNth, "math.nth_root", Sig::Fixed(&[R, R], Some(Real))),

    // ---- batch C: more text ----
    (CountWords, "str.count_words", Sig::Fixed(&[S], Some(Int))),
    (CountLines, "str.count_lines", Sig::Fixed(&[S], Some(Int))),
    (CountChars, "str.count_chars", Sig::Fixed(&[S], Some(Int))),
    (CountVowels, "str.count_vowels", Sig::Fixed(&[S], Some(Int))),
    (TruncateTo, "str.truncate", Sig::Fixed(&[S, I], Some(Str))),
    (TruncateWords, "str.truncate_words", Sig::Fixed(&[S, I], Some(Str))),
    (IndentBy, "str.indent", Sig::Fixed(&[S, I], Some(Str))),
    (StripPrefix, "str.strip_prefix", Sig::Fixed(&[S, S], Some(Str))),
    (StripSuffix, "str.strip_suffix", Sig::Fixed(&[S, S], Some(Str))),
    (MaskAll, "str.mask", Sig::Fixed(&[S], Some(Str))),
    (MaskMiddle, "str.mask_middle", Sig::Fixed(&[S, I], Some(Str))),
    (InitialsOf, "str.initials", Sig::Fixed(&[S], Some(Str))),
    (AcronymOf, "str.acronym", Sig::Fixed(&[S], Some(Str))),
    (AtbashApply, "encode.atbash", Sig::Fixed(&[S], Some(Str))),
    (VigenereEncode, "encode.vigenere", Sig::Fixed(&[S, S], Some(Str))),
    (VigenereDecode, "encode.from_vigenere", Sig::Fixed(&[S, S], Some(Str))),
    (Rot47Apply, "encode.rot47", Sig::Fixed(&[S], Some(Str))),
    (BinEncode, "encode.binary", Sig::Fixed(&[S], Some(Str))),
    (BinDecode, "encode.from_binary", Sig::Fixed(&[S], Some(Str))),
    (Base32Encode, "encode.base32", Sig::Fixed(&[S], Some(Str))),
    (Base32Decode, "encode.from_base32", Sig::Fixed(&[S], Some(Str))),
    (HtmlEscape, "encode.html", Sig::Fixed(&[S], Some(Str))),
    (HtmlUnescape, "encode.from_html", Sig::Fixed(&[S], Some(Str))),
    (WordsReverse, "str.reverse_words", Sig::Fixed(&[S], Some(Str))),
    (WordsFirst, "str.first_word", Sig::Fixed(&[S], Some(Str))),
    (WordsLast, "str.last_word", Sig::Fixed(&[S], Some(Str))),
    (UnicodeCodepoint, "unicode.codepoint", Sig::Fixed(&[S], Some(Int))),
    (UnicodeFromCodepoint, "unicode.from_codepoint", Sig::Fixed(&[I], Some(Str))),
    (UnicodeSize, "unicode.size", Sig::Fixed(&[S], Some(Int))),
    (NormalizeSpaces, "str.normalize_spaces", Sig::Fixed(&[S], Some(Str))),
    (AnagramOf, "str.is_anagram", Sig::Fixed(&[S, S], Some(Bool))),
    (QuoteAdd, "str.quote", Sig::Fixed(&[S], Some(Str))),
    (RleEncode, "encode.rle", Sig::Fixed(&[S], Some(Str))),
    (RleDecode, "encode.from_rle", Sig::Fixed(&[S], Some(Str))),
    (WrapAt, "str.wrap", Sig::Fixed(&[S, I], Some(Str))),

    // ---- batch D: science, finance, geometry, dates ----
    (BmiValue, "health.bmi", Sig::Fixed(&[R, R], Some(Real))),
    (BmiCategory, "health.bmi_category", Sig::Fixed(&[R], Some(Str))),
    (OhmVoltage, "elec.voltage", Sig::Fixed(&[R, R], Some(Real))),
    (OhmCurrent, "elec.current", Sig::Fixed(&[R, R], Some(Real))),
    (OhmResistance, "elec.resistance", Sig::Fixed(&[R, R], Some(Real))),
    (PhysicsForce, "physics.force", Sig::Fixed(&[R, R], Some(Real))),
    (PhysicsKinetic, "physics.kinetic", Sig::Fixed(&[R, R], Some(Real))),
    (PhysicsMomentum, "physics.momentum", Sig::Fixed(&[R, R], Some(Real))),
    (WaveFrequency, "physics.wave_frequency", Sig::Fixed(&[R, R], Some(Real))),
    (WaveWavelength, "physics.wavelength", Sig::Fixed(&[R, R], Some(Real))),
    (WavePeriod, "physics.wave_period", Sig::Fixed(&[R], Some(Real))),
    (GravityOn, "physics.gravity_on", Sig::Fixed(&[S], Some(Real))),
    (InterestSimple, "finance.simple_interest", Sig::Fixed(&[R, R, R], Some(Real))),
    (InterestCompound, "finance.compound_interest", Sig::Fixed(&[R, R, R], Some(Real))),
    (LoanPayment, "finance.loan_payment", Sig::Fixed(&[R, R, I], Some(Real))),
    (TipAmount, "finance.tip", Sig::Fixed(&[R, R], Some(Real))),
    (TipTotal, "finance.tip_total", Sig::Fixed(&[R, R], Some(Real))),
    (DiscountApply, "finance.discount", Sig::Fixed(&[R, R], Some(Real))),
    (DiscountSaved, "finance.discount_saved", Sig::Fixed(&[R, R], Some(Real))),
    (RoiPercent, "finance.roi", Sig::Fixed(&[R, R], Some(Real))),
    (MoneyFormat, "finance.format", Sig::Fixed(&[R], Some(Str))),
    (BearingBetween, "geo.bearing", Sig::Fixed(&[R, R, R, R], Some(Real))),
    (TriangleHypotenuse, "geom.hypotenuse", Sig::Fixed(&[R, R], Some(Real))),
    (TriangleHeron, "geom.triangle_heron", Sig::Fixed(&[R, R, R], Some(Real))),
    (TriangleIsRight, "geom.is_right_triangle", Sig::Fixed(&[R, R, R], Some(Bool))),
    (CircleCircumference, "geom.circle_circumference", Sig::Fixed(&[R], Some(Real))),
    (CircleDiameter, "geom.circle_diameter", Sig::Fixed(&[R], Some(Real))),
    (RectanglePerimeter, "geom.rect_perimeter", Sig::Fixed(&[R, R], Some(Real))),
    (RectangleDiagonal, "geom.rect_diagonal", Sig::Fixed(&[R, R], Some(Real))),
    (SphereSurface, "geom.sphere_surface", Sig::Fixed(&[R], Some(Real))),
    (CylinderVolume, "geom.cylinder_volume", Sig::Fixed(&[R, R], Some(Real))),
    (CylinderSurface, "geom.cylinder_surface", Sig::Fixed(&[R, R], Some(Real))),
    (ConeVolume, "geom.cone_volume", Sig::Fixed(&[R, R], Some(Real))),
    (ConeSurface, "geom.cone_surface", Sig::Fixed(&[R, R], Some(Real))),
    (WeekdayOf, "clock.weekday", Sig::Fixed(&[I], Some(Str))),
    (MonthName, "clock.month_name", Sig::Fixed(&[I], Some(Str))),
    (MonthDays, "clock.month_days", Sig::Fixed(&[I, I], Some(Int))),
    (LeapYear, "clock.is_leap", Sig::Fixed(&[I], Some(Bool))),
    (AgeYears, "clock.age", Sig::Fixed(&[I, I], Some(Int))),
    (SeasonOf, "clock.season", Sig::Fixed(&[I], Some(Str))),
    (GradeLetter, "stats.letter_grade", Sig::Fixed(&[R], Some(Str))),
    (LogicXor, "bits.bool_xor", Sig::Fixed(&[Bool, Bool], Some(Bool))),
    (LogicImplies, "bits.implies", Sig::Fixed(&[Bool, Bool], Some(Bool))),
    (LogicNand, "bits.nand", Sig::Fixed(&[Bool, Bool], Some(Bool))),
    (LogicNor, "bits.nor", Sig::Fixed(&[Bool, Bool], Some(Bool))),
    (YesnoOf, "str.yes_no", Sig::Fixed(&[Bool], Some(Str))),
    (ScientificNotation, "numbers.scientific", Sig::Fixed(&[R], Some(Str))),
    (FractionToDecimal, "numbers.fraction_to_decimal", Sig::Fixed(&[I, I], Some(Real))),
    (FractionSimplify, "numbers.simplify_fraction", Sig::Fixed(&[I, I], Some(Str))),
    (HeartrateMax, "health.max_heart_rate", Sig::Fixed(&[I], Some(Int))),
    (HeartrateZone, "health.heart_zone", Sig::Fixed(&[I, I], Some(Int))),

    // ---- batch E: hashing, validation, randomness, ids, utilities ----
    (FnvHash, "hash.fnv", Sig::Fixed(&[S], Some(Int))),
    (Djb2Hash, "hash.djb2", Sig::Fixed(&[S], Some(Int))),
    (SdbmHash, "hash.sdbm", Sig::Fixed(&[S], Some(Int))),
    (AdlerValue, "hash.adler32", Sig::Fixed(&[S], Some(Int))),
    (Ipv4Valid, "valid.ipv4", Sig::Fixed(&[S], Some(Bool))),
    (MacValid, "valid.mac", Sig::Fixed(&[S], Some(Bool))),
    (HexcolorValid, "valid.hex_color", Sig::Fixed(&[S], Some(Bool))),
    (WeburlValid, "valid.url", Sig::Fixed(&[S], Some(Bool))),
    (DiceRoll, "pick.dice", Sig::Fixed(&[I], Some(Int))),
    (DiceMany, "pick.dice_many", Sig::Fixed(&[I, I], Some(Int))),
    (CoinFlip, "pick.coin", Sig::Fixed(&[], Some(Bool))),
    (PickBetween, "pick.between", Sig::Fixed(&[I, I], Some(Int))),
    (PickChance, "pick.chance", Sig::Fixed(&[R], Some(Bool))),
    (TokenHex, "pick.token", Sig::Fixed(&[I], Some(Str))),
    (PasswordMake, "pick.password", Sig::Fixed(&[I], Some(Str))),
    (NanoidMake, "pick.nanoid", Sig::Fixed(&[], Some(Str))),
    (OtpCode, "pick.otp", Sig::Fixed(&[], Some(Int))),
    (LoremWords, "pick.lorem", Sig::Fixed(&[I], Some(Str))),
    (RandcolorHex, "color.random", Sig::Fixed(&[], Some(Str))),
    (FactorCount, "numbers.divisor_count", Sig::Fixed(&[I], Some(Int))),
    (FactorSum, "numbers.divisor_sum", Sig::Fixed(&[I], Some(Int))),
    (TotientOf, "numbers.totient", Sig::Fixed(&[I], Some(Int))),
    (CompareOf, "math.compare", Sig::Fixed(&[R, R], Some(Int))),
    (ClampintBetween, "math.clamp_int", Sig::Fixed(&[I, I, I], Some(Int))),
    (PowSquare, "math.square", Sig::Fixed(&[R], Some(Real))),
    (PowCube, "math.cube", Sig::Fixed(&[R], Some(Real))),
    (CapsFirst, "str.capitalize", Sig::Fixed(&[S], Some(Str))),
    (SwapcaseApply, "str.swap_case", Sig::Fixed(&[S], Some(Str))),
    (ConsonantsCount, "str.count_consonants", Sig::Fixed(&[S], Some(Int))),
    (Point3Distance, "vec.distance3", Sig::Fixed(&[R, R, R, R, R, R], Some(Real))),
    (MidpointOf, "vec.midpoint", Sig::Fixed(&[R, R], Some(Real))),
    (IsqrtOf, "math.isqrt", Sig::Fixed(&[I], Some(Int))),
    (CycleIndex, "math.cycle_index", Sig::Fixed(&[I, I], Some(Int))),
    (DigitrootOf, "numbers.digital_root", Sig::Fixed(&[I], Some(Int))),

    // ---- batch F: advanced geometry, finance, weather, physics ----
    (TrapezoidArea, "geom.trapezoid_area", Sig::Fixed(&[R, R, R], Some(Real))),
    (EllipseArea, "geom.ellipse_area", Sig::Fixed(&[R, R], Some(Real))),
    (EllipsePerimeter, "geom.ellipse_perimeter", Sig::Fixed(&[R, R], Some(Real))),
    (PentagonArea, "geom.pentagon_area", Sig::Fixed(&[R], Some(Real))),
    (HexagonArea, "geom.hexagon_area", Sig::Fixed(&[R], Some(Real))),
    (PolygonInteriorAngle, "geom.polygon_angle", Sig::Fixed(&[I], Some(Real))),
    (PolygonArea, "geom.polygon_area", Sig::Fixed(&[I, R], Some(Real))),
    (PyramidVolume, "geom.pyramid_volume", Sig::Fixed(&[R, R], Some(Real))),
    (PrismVolume, "geom.prism_volume", Sig::Fixed(&[R, R], Some(Real))),
    (TorusVolume, "geom.torus_volume", Sig::Fixed(&[R, R], Some(Real))),
    (CuboidVolume, "geom.cuboid_volume", Sig::Fixed(&[R, R, R], Some(Real))),
    (CuboidSurface, "geom.cuboid_surface", Sig::Fixed(&[R, R, R], Some(Real))),
    (AnnulusArea, "geom.annulus_area", Sig::Fixed(&[R, R], Some(Real))),
    (SavingsFutureValue, "finance.savings", Sig::Fixed(&[R, R, I], Some(Real))),
    (DepreciationStraightLine, "finance.depreciation", Sig::Fixed(&[R, R, I], Some(Real))),
    (CentsToCents, "finance.to_cents", Sig::Fixed(&[R], Some(Int))),
    (CentsFromCents, "finance.from_cents", Sig::Fixed(&[I], Some(Real))),
    (MarkupPrice, "finance.markup_price", Sig::Fixed(&[R, R], Some(Real))),
    (MarkupMargin, "finance.markup_margin", Sig::Fixed(&[R, R], Some(Real))),
    (BmrMen, "health.bmr_men", Sig::Fixed(&[R, R, I], Some(Real))),
    (BmrWomen, "health.bmr_women", Sig::Fixed(&[R, R, I], Some(Real))),
    (WindChill, "weather.wind_chill", Sig::Fixed(&[R, R], Some(Real))),
    (HeatIndex, "weather.heat_index", Sig::Fixed(&[R, R], Some(Real))),
    (DewpointOf, "weather.dew_point", Sig::Fixed(&[R, R], Some(Real))),
    (QuadraticDiscriminant, "math.discriminant", Sig::Fixed(&[R, R, R], Some(Real))),
    (QuadraticRoot1, "math.quadratic_root1", Sig::Fixed(&[R, R, R], Some(Real))),
    (QuadraticRoot2, "math.quadratic_root2", Sig::Fixed(&[R, R, R], Some(Real))),
    (MotionSpeed, "physics.speed", Sig::Fixed(&[R, R], Some(Real))),
    (MotionTime, "physics.travel_time", Sig::Fixed(&[R, R], Some(Real))),
    (MotionDistance, "physics.travel_distance", Sig::Fixed(&[R, R], Some(Real))),
    (AprToMonthly, "finance.monthly_rate", Sig::Fixed(&[R], Some(Real))),
    (AprToAnnual, "finance.annual_rate", Sig::Fixed(&[R], Some(Real))),

    // ---- module "grid": fast contiguous float arrays (grid type at the checker; int handle at run time) ----
    (GridRange, "nungw.range", Sig::Flexible { function: true }),
    (GridReadBytes, "nungw.read_bytes", Sig::Flexible { function: true }),
    (GridRelu, "nungw.relu", Sig::Flexible { function: true }),
    (GridSoftmax, "nungw.softmax", Sig::Flexible { function: true }),
    (GridArgmaxAxis, "nungw.argmax_axis", Sig::Flexible { function: true }),
    (GridArgminAxis, "nungw.argmin_axis", Sig::Flexible { function: true }),
    (GridSave, "nungw.save", Sig::Flexible { function: false }),
    (GridLoad, "nungw.load", Sig::Flexible { function: true }),
    (GridReadImage, "nungw.read_image", Sig::Flexible { function: true }),
    (GridZeros, "nungw.zeros", Sig::Flexible { function: true }),
    (GridFill, "nungw.fill", Sig::Flexible { function: true }),
    (GridOf, "nungw.of", Sig::Flexible { function: true }),
    (GridSize, "nungw.size", Sig::Flexible { function: true }),
    (GridGet, "nungw.get", Sig::Flexible { function: true }),
    (GridSet, "nungw.set", Sig::Flexible { function: false }),
    (GridFree, "nungw.free", Sig::Flexible { function: false }),
    (GridToList, "nungw.to_list", Sig::Flexible { function: true }),
    (GridAdd, "nungw.add", Sig::Flexible { function: true }),
    (GridSub, "nungw.sub", Sig::Flexible { function: true }),
    (GridMul, "nungw.mul", Sig::Flexible { function: true }),
    (GridDiv, "nungw.div", Sig::Flexible { function: true }),
    (GridScale, "nungw.scale", Sig::Flexible { function: true }),
    (GridOffset, "nungw.offset", Sig::Flexible { function: true }),
    (GridSubScalar, "nungw.sub_scalar", Sig::Flexible { function: true }),
    (GridScalarSub, "nungw.scalar_sub", Sig::Flexible { function: true }),
    (GridDivScalar, "nungw.div_scalar", Sig::Flexible { function: true }),
    (GridScalarDiv, "nungw.scalar_div", Sig::Flexible { function: true }),
    (GridSqrt, "nungw.sqrt", Sig::Flexible { function: true }),
    (GridSquare, "nungw.square", Sig::Flexible { function: true }),
    (GridAbs, "nungw.abs", Sig::Flexible { function: true }),
    (GridSum, "nungw.sum", Sig::Flexible { function: true }),
    (GridMean, "nungw.mean", Sig::Flexible { function: true }),
    (GridMax, "nungw.max", Sig::Flexible { function: true }),
    (GridMin, "nungw.min", Sig::Flexible { function: true }),
    (GridDot, "nungw.dot", Sig::Flexible { function: true }),
    (GridSumSquares, "nungw.sum_squares", Sig::Flexible { function: true }),
    (GridNorm, "nungw.norm", Sig::Flexible { function: true }),
    (GridEval, "nungw.eval", Sig::Flexible { function: true }),
    (GridMatmul, "nungw.matmul", Sig::Flexible { function: true }),
    (GridGpu, "nungw.gpu", Sig::Flexible { function: true }),
    (GridToGpu, "nungw.to_gpu", Sig::Flexible { function: true }),
    (GridToCpu, "nungw.to_cpu", Sig::Flexible { function: true }),
    (GridMatmulTA, "nungw.matmul_ta", Sig::Flexible { function: true }),
    (GridMatmulTB, "nungw.matmul_tb", Sig::Flexible { function: true }),
    (GridExp, "nungw.exp", Sig::Flexible { function: true }),
    (GridExp2, "nungw.exp2", Sig::Flexible { function: true }),
    (GridExpm1, "nungw.expm1", Sig::Flexible { function: true }),
    (GridLog, "nungw.log", Sig::Flexible { function: true }),
    (GridLog2, "nungw.log2", Sig::Flexible { function: true }),
    (GridLog10, "nungw.log10", Sig::Flexible { function: true }),
    (GridLog1p, "nungw.log1p", Sig::Flexible { function: true }),
    (GridSin, "nungw.sin", Sig::Flexible { function: true }),
    (GridCos, "nungw.cos", Sig::Flexible { function: true }),
    (GridTan, "nungw.tan", Sig::Flexible { function: true }),
    (GridAsin, "nungw.asin", Sig::Flexible { function: true }),
    (GridAcos, "nungw.acos", Sig::Flexible { function: true }),
    (GridAtan, "nungw.atan", Sig::Flexible { function: true }),
    (GridSinh, "nungw.sinh", Sig::Flexible { function: true }),
    (GridCosh, "nungw.cosh", Sig::Flexible { function: true }),
    (GridTanh, "nungw.tanh", Sig::Flexible { function: true }),
    (GridAsinh, "nungw.asinh", Sig::Flexible { function: true }),
    (GridAcosh, "nungw.acosh", Sig::Flexible { function: true }),
    (GridAtanh, "nungw.atanh", Sig::Flexible { function: true }),
    (GridFloor, "nungw.floor", Sig::Flexible { function: true }),
    (GridCeil, "nungw.ceil", Sig::Flexible { function: true }),
    (GridRound, "nungw.round", Sig::Flexible { function: true }),
    (GridTrunc, "nungw.trunc", Sig::Flexible { function: true }),
    (GridSign, "nungw.sign", Sig::Flexible { function: true }),
    (GridCbrt, "nungw.cbrt", Sig::Flexible { function: true }),
    (GridRecip, "nungw.recip", Sig::Flexible { function: true }),
    (GridNeg, "nungw.neg", Sig::Flexible { function: true }),
    (GridDegrees, "nungw.degrees", Sig::Flexible { function: true }),
    (GridRadians, "nungw.radians", Sig::Flexible { function: true }),
    (GridPow, "nungw.pow", Sig::Flexible { function: true }),
    (GridAtan2, "nungw.atan2", Sig::Flexible { function: true }),
    (GridHypot, "nungw.hypot", Sig::Flexible { function: true }),
    (GridMod, "nungw.mod", Sig::Flexible { function: true }),
    (GridMaximum, "nungw.maximum", Sig::Flexible { function: true }),
    (GridMinimum, "nungw.minimum", Sig::Flexible { function: true }),
    (GridProd, "nungw.prod", Sig::Flexible { function: true }),
    (GridVar, "nungw.var", Sig::Flexible { function: true }),
    (GridStd, "nungw.std", Sig::Flexible { function: true }),
    (GridMedian, "nungw.median", Sig::Flexible { function: true }),
    (GridArgmax, "nungw.argmax", Sig::Flexible { function: true }),
    (GridArgmin, "nungw.argmin", Sig::Flexible { function: true }),
    (GridPtp, "nungw.ptp", Sig::Flexible { function: true }),
    (GridFft, "nungw.fft", Sig::Flexible { function: true }),
    (GridIfft, "nungw.ifft", Sig::Flexible { function: true }),
    (GridCabs, "nungw.cabs", Sig::Flexible { function: true }),
    (GridSolve, "nungw.solve", Sig::Flexible { function: true }),
    (GridInv, "nungw.inv", Sig::Flexible { function: true }),
    (GridDet, "nungw.det", Sig::Flexible { function: true }),
    (GridTranspose, "nungw.transpose", Sig::Flexible { function: true }),
    (GridShape, "nungw.shape", Sig::Flexible { function: true }),
    (GridNdim, "nungw.ndim", Sig::Flexible { function: true }),
    (GridReshape, "nungw.reshape", Sig::Flexible { function: true }),
    (GridSumAxis, "nungw.sum_axis", Sig::Flexible { function: true }),
    (GridMeanAxis, "nungw.mean_axis", Sig::Flexible { function: true }),
    (GridMaxAxis, "nungw.max_axis", Sig::Flexible { function: true }),
    (GridMinAxis, "nungw.min_axis", Sig::Flexible { function: true }),
    (GridProdAxis, "nungw.prod_axis", Sig::Flexible { function: true }),
    (GridAt, "nungw.at", Sig::Flexible { function: true }),
    (GridRand, "nungw.rand", Sig::Flexible { function: true }),
    (GridRandn, "nungw.randn", Sig::Flexible { function: true }),
    (GridEye, "nungw.eye", Sig::Flexible { function: true }),
    (GridCumsum, "nungw.cumsum", Sig::Flexible { function: true }),
    (GridCumprod, "nungw.cumprod", Sig::Flexible { function: true }),
    (GridSort, "nungw.sort", Sig::Flexible { function: true }),
    (GridArgsort, "nungw.argsort", Sig::Flexible { function: true }),
    (GridClip, "nungw.clip", Sig::Flexible { function: true }),
    (GridConcat, "nungw.concat", Sig::Flexible { function: true }),
    (GridWhere, "nungw.where", Sig::Flexible { function: true }),
    (GridConcatAxis, "nungw.concat_axis", Sig::Flexible { function: true }),
    (GridSlice, "nungw.slice", Sig::Flexible { function: true }),
    (GridRows, "nungw.rows", Sig::Flexible { function: true }),
    (GridEigvalsSym, "nungw.eigvals_sym", Sig::Flexible { function: true }),
    (GridEigvecsSym, "nungw.eigvecs_sym", Sig::Flexible { function: true }),
    (GridSingularValues, "nungw.singular_values", Sig::Flexible { function: true }),
    (GridSvdU, "nungw.svd_u", Sig::Flexible { function: true }),
    (GridSvdV, "nungw.svd_v", Sig::Flexible { function: true }),
    (GridLstsq, "nungw.lstsq", Sig::Flexible { function: true }),
    (CounterItems, "counter.items", Sig::Flexible { function: true }),
    (CounterChars, "counter.chars", Sig::Flexible { function: true }),
    (CounterWords, "counter.words", Sig::Flexible { function: true }),
    (WebPost, "web.post", Sig::Fixed(&[S, S], Some(Str))),
    (WebStatus, "web.status", Sig::Fixed(&[S], Some(Int))),
    (WebDownload, "web.download", Sig::Fixed(&[S, S], None)),
    (DataPretty, "data.pretty", Sig::Fixed(&[S], Some(Str))),
    (DataType, "data.type", Sig::Fixed(&[S, S], Some(Str))),
    (TextSplit, "text.split", Sig::Flexible { function: true }),
    (TextCount, "text.count", Sig::Fixed(&[S, S], Some(Int))),
    (TextGroup, "text.group", Sig::Fixed(&[S, S, I], Some(Str))),
    (ChartLine, "chart.line", Sig::Flexible { function: false }),
    (ChartBars, "chart.bars", Sig::Flexible { function: false }),
    (ChartScatter, "chart.scatter", Sig::Flexible { function: false }),
    (TableHeaders, "table.headers", Sig::Flexible { function: true }),
    (TableColumn, "table.column", Sig::Flexible { function: true }),
    (TableNumbers, "table.numbers", Sig::Flexible { function: true }),
    (TableRows, "table.rows", Sig::Fixed(&[S], Some(Int))),
    (TableMean, "table.mean", Sig::Fixed(&[S, S], Some(Real))),
    (TableSum, "table.sum", Sig::Fixed(&[S, S], Some(Real))),
    (IterCombinations, "iter.combinations", Sig::Flexible { function: true }),
    (IterPermutations, "iter.permutations", Sig::Flexible { function: true }),
    (IterProduct, "iter.product", Sig::Flexible { function: true }),
    (PickShuffle, "pick.shuffle", Sig::Flexible { function: false }),
    (PickChoice, "pick.choice", Sig::Flexible { function: true }),
    (PickSample, "pick.sample", Sig::Flexible { function: true }),
    (ClockAdd, "clock.add", Sig::Fixed(&[I, I], Some(Int))),
    (ClockDiff, "clock.diff", Sig::Fixed(&[I, I], Some(Int))),

    // ======== batch G1 ========
    (GlucMgdlToMmol, "health.glucose_mmol", Sig::Fixed(&[R], Some(Real))),
    (GlucMmolToMgdl, "health.glucose_mgdl", Sig::Fixed(&[R], Some(Real))),
    (ScreenPpi, "geom.ppi", Sig::Fixed(&[R, R, R], Some(Real))),
    (AspectRatio, "geom.aspect_ratio", Sig::Fixed(&[R, R], Some(Real))),
    (BeaufortFromKmh, "weather.beaufort", Sig::Fixed(&[R], Some(Int))),
    (QuakeEnergy, "physics.quake_energy", Sig::Fixed(&[R], Some(Real))),
    (WrapvInto, "math.wrap", Sig::Fixed(&[R, R, R], Some(Real))),
    (SmoothstepOf, "math.smoothstep", Sig::Fixed(&[R, R, R], Some(Real))),
    (StepAt, "math.step", Sig::Fixed(&[R, R], Some(Real))),
    (SincOf, "math.sinc", Sig::Fixed(&[R], Some(Real))),
    (SigmoidOf, "math.sigmoid", Sig::Fixed(&[R], Some(Real))),
    (ReluOf, "math.relu", Sig::Fixed(&[R], Some(Real))),
    (SoftsignOf, "math.softsign", Sig::Fixed(&[R], Some(Real))),
    (GaussPdf, "math.gauss", Sig::Fixed(&[R, R, R], Some(Real))),
    (ErfOf, "math.erf", Sig::Fixed(&[R], Some(Real))),
    (GammafOf, "math.gamma", Sig::Fixed(&[R], Some(Real))),
    (HarmonicNumber, "numbers.harmonic", Sig::Fixed(&[I], Some(Real))),
    (GeoseriesSum, "numbers.geometric_sum", Sig::Fixed(&[R, R, I], Some(Real))),
    (ArithseriesSum, "numbers.arithmetic_sum", Sig::Fixed(&[R, R, I], Some(Real))),
    (ModuloWrap, "math.wrap_int", Sig::Fixed(&[I, I], Some(Int))),
    (ModuloFloordiv, "math.floor_div", Sig::Fixed(&[I, I], Some(Int))),
    (Hypot3Of, "math.hypot3", Sig::Fixed(&[R, R, R], Some(Real))),
    (FracPart, "math.fraction_part", Sig::Fixed(&[R], Some(Real))),
    (FracWhole, "math.whole_part", Sig::Fixed(&[R], Some(Real))),
    (ReciprocalOf, "math.reciprocal", Sig::Fixed(&[R], Some(Real))),
    (PreciseLog1p, "math.log1p", Sig::Fixed(&[R], Some(Real))),
    (PreciseExpm1, "math.expm1", Sig::Fixed(&[R], Some(Real))),
    (RotstrLeft, "str.rotate_left", Sig::Fixed(&[S, I], Some(Str))),
    (RotstrRight, "str.rotate_right", Sig::Fixed(&[S, I], Some(Str))),
    (ZfillOf, "str.zfill", Sig::Fixed(&[S, I], Some(Str))),
    (NospacesOf, "str.remove_spaces", Sig::Fixed(&[S], Some(Str))),
    (DigitsonlyOf, "str.digits_only", Sig::Fixed(&[S], Some(Str))),
    (LettersonlyOf, "str.letters_only", Sig::Fixed(&[S], Some(Str))),
    (DisemvowelOf, "str.remove_vowels", Sig::Fixed(&[S], Some(Str))),
    (ScreamingOf, "str.constant_case", Sig::Fixed(&[S], Some(Str))),
    (DotcaseOf, "str.dot_case", Sig::Fixed(&[S], Some(Str))),
    (PathcaseOf, "str.path_case", Sig::Fixed(&[S], Some(Str))),
    (SentencecaseOf, "str.sentence_case", Sig::Fixed(&[S], Some(Str))),
    (DedupChars, "str.dedup", Sig::Fixed(&[S], Some(Str))),
    (ExpandtabsOf, "str.expand_tabs", Sig::Fixed(&[S, I], Some(Str))),
    (Rot5Digits, "encode.rot5", Sig::Fixed(&[S], Some(Str))),
    (HammingDistance, "str.hamming", Sig::Fixed(&[S, S], Some(Int))),
    (LevenshteinDistance, "str.levenshtein", Sig::Fixed(&[S, S], Some(Int))),
    (SoundexOf, "str.soundex", Sig::Fixed(&[S], Some(Str))),
    (SyllablesCount, "str.syllables", Sig::Fixed(&[S], Some(Int))),
    (AvgwordAverage, "str.average_word", Sig::Fixed(&[S], Some(Real))),
    (ReadtimeMinutes, "str.reading_minutes", Sig::Fixed(&[S], Some(Real))),

    // ======== batch G2 ========
    (KinVfinal, "physics.final_velocity", Sig::Fixed(&[R, R, R], Some(Real))),
    (KinDistance, "physics.kinematic_distance", Sig::Fixed(&[R, R, R], Some(Real))),
    (ProjRange, "physics.projectile_range", Sig::Fixed(&[R, R], Some(Real))),
    (ProjMaxHeight, "physics.projectile_max_height", Sig::Fixed(&[R, R], Some(Real))),
    (ProjFlightTime, "physics.projectile_flight_time", Sig::Fixed(&[R, R], Some(Real))),
    (PendPeriod, "physics.pendulum_period", Sig::Fixed(&[R], Some(Real))),
    (SpringPeriod, "physics.spring_period", Sig::Fixed(&[R, R], Some(Real))),
    (SpringForce, "physics.spring_force", Sig::Fixed(&[R, R], Some(Real))),
    (LensFocal, "physics.lens_focal", Sig::Fixed(&[R, R], Some(Real))),
    (LensDiopter, "physics.lens_diopter", Sig::Fixed(&[R], Some(Real))),
    (ResSeries, "elec.resistors_series", Sig::Fixed(&[R, R], Some(Real))),
    (ResParallel, "elec.resistors_parallel", Sig::Fixed(&[R, R], Some(Real))),
    (CapSeries, "elec.capacitors_series", Sig::Fixed(&[R, R], Some(Real))),
    (CapParallel, "elec.capacitors_parallel", Sig::Fixed(&[R, R], Some(Real))),
    (BuoyForce, "physics.buoyancy", Sig::Fixed(&[R, R], Some(Real))),
    (SpecGravity, "physics.specific_gravity", Sig::Fixed(&[R], Some(Real))),
    (ThermoEnergy, "physics.heat_energy", Sig::Fixed(&[R, R, R], Some(Real))),
    (EfficiencyPercent, "physics.efficiency", Sig::Fixed(&[R, R], Some(Real))),
    (WorkJoules, "physics.work", Sig::Fixed(&[R, R], Some(Real))),
    (MomentOf, "physics.moment", Sig::Fixed(&[R, R], Some(Real))),
    (ImpulseOf, "physics.impulse", Sig::Fixed(&[R, R], Some(Real))),
    (DopplerObserved, "physics.doppler", Sig::Fixed(&[R, R, R], Some(Real))),
    (EscapeVelocity, "physics.escape_velocity", Sig::Fixed(&[R, R], Some(Real))),
    (OrbitPeriod, "physics.orbit_period", Sig::Fixed(&[R, R], Some(Real))),
    (RedshiftZ, "physics.redshift", Sig::Fixed(&[R, R], Some(Real))),
    (LorentzFactor, "physics.lorentz", Sig::Fixed(&[R], Some(Real))),
    (HalflifeRemaining, "physics.half_life", Sig::Fixed(&[R, R, R], Some(Real))),
    (DecayAmount, "physics.decay", Sig::Fixed(&[R, R, R], Some(Real))),
    (GrowthAmount, "finance.growth", Sig::Fixed(&[R, R, R], Some(Real))),
    (Rule72Years, "finance.rule72", Sig::Fixed(&[R], Some(Real))),
    (AnnuityPv, "finance.annuity", Sig::Fixed(&[R, R, I], Some(Real))),
    (BreakevenUnits, "finance.breakeven", Sig::Fixed(&[R, R, R], Some(Real))),
    (ProfitAmount, "finance.profit", Sig::Fixed(&[R, R], Some(Real))),
    (ProfitMargin, "finance.profit_margin", Sig::Fixed(&[R, R], Some(Real))),
    (CommissionOf, "finance.commission", Sig::Fixed(&[R, R], Some(Real))),
    (WageWeekly, "finance.weekly_wage", Sig::Fixed(&[R, R], Some(Real))),
    (WageOvertime, "finance.overtime_wage", Sig::Fixed(&[R, R], Some(Real))),
    (InflationAdjust, "finance.inflation_adjust", Sig::Fixed(&[R, R, R], Some(Real))),
    (IdealweightForHeight, "health.ideal_weight", Sig::Fixed(&[R], Some(Real))),
    (TdeeFromBmr, "health.tdee", Sig::Fixed(&[R, R], Some(Real))),
    (WaterDaily, "health.daily_water", Sig::Fixed(&[R], Some(Real))),
    (DosageByWeight, "health.dosage", Sig::Fixed(&[R, R], Some(Real))),
    (GforceTurn, "physics.g_force", Sig::Fixed(&[R, R], Some(Real))),
    (GearRatio, "physics.gear_ratio", Sig::Fixed(&[R, R], Some(Real))),
    (AutonomyDistance, "elec.range", Sig::Fixed(&[R, R], Some(Real))),
    (EmissionsFromKm, "weather.emissions", Sig::Fixed(&[R, R], Some(Real))),
    (SolarWatts, "elec.solar_watts", Sig::Fixed(&[R, R, R], Some(Real))),
    (BatteryRuntime, "elec.battery_runtime", Sig::Fixed(&[R, R], Some(Real))),
    (LedResistor, "elec.led_resistor", Sig::Fixed(&[R, R, R], Some(Real))),
    (FreefallVelocity, "physics.fall_velocity", Sig::Fixed(&[R], Some(Real))),
    (FreefallDistance, "physics.fall_distance", Sig::Fixed(&[R], Some(Real))),
    (TetraVolume, "geom.tetrahedron_volume", Sig::Fixed(&[R], Some(Real))),
    (TetraSurface, "geom.tetrahedron_surface", Sig::Fixed(&[R], Some(Real))),
    (OctaVolume, "geom.octahedron_volume", Sig::Fixed(&[R], Some(Real))),
    (ParallelogramArea, "geom.parallelogram_area", Sig::Fixed(&[R, R], Some(Real))),
    (RhombusArea, "geom.rhombus_area", Sig::Fixed(&[R, R], Some(Real))),
    (SectorArea, "geom.sector_area", Sig::Fixed(&[R, R], Some(Real))),
    (SectorArc, "geom.sector_arc", Sig::Fixed(&[R, R], Some(Real))),
    (EllipsoidVolume, "geom.ellipsoid_volume", Sig::Fixed(&[R, R, R], Some(Real))),
    (NgonPerimeter, "geom.ngon_perimeter", Sig::Fixed(&[I, R], Some(Real))),
    (NgonApothem, "geom.ngon_apothem", Sig::Fixed(&[I, R], Some(Real))),
    (FrustumVolume, "geom.frustum_volume", Sig::Fixed(&[R, R, R], Some(Real))),
    (InclinePctToDeg, "geom.incline_degrees", Sig::Fixed(&[R], Some(Real))),
    (InclineDegToPct, "geom.incline_percent", Sig::Fixed(&[R], Some(Real))),

    // ======== batch G3 ========
    (ApproxEqual, "math.approx_equal", Sig::Fixed(&[R, R, R], Some(Bool))),
    (ProportionSolve, "math.proportion", Sig::Fixed(&[R, R, R], Some(Real))),
    (MeansOf2, "stats.mean2", Sig::Fixed(&[R, R], Some(Real))),
    (MeansGeometric2, "stats.geometric_mean2", Sig::Fixed(&[R, R], Some(Real))),
    (MeansHarmonic2, "stats.harmonic_mean2", Sig::Fixed(&[R, R], Some(Real))),
    (BankersRound, "math.round_bankers", Sig::Fixed(&[R], Some(Int))),
    (PluralOf, "str.plural", Sig::Fixed(&[S, I], Some(Str))),
    (AbbreviateNumber, "numbers.abbreviate", Sig::Fixed(&[R], Some(Str))),
    (GpaFromPercent, "stats.gpa", Sig::Fixed(&[R], Some(Real))),
    (CurveGrade, "stats.curve", Sig::Fixed(&[R, R], Some(Real))),
    (ZscoreOf, "stats.zscore", Sig::Fixed(&[R, R, R], Some(Real))),
    (MinmaxnormOf, "stats.normalize", Sig::Fixed(&[R, R, R], Some(Real))),
    (Clamp01Of, "math.clamp01", Sig::Fixed(&[R], Some(Real))),
    (CerpOf, "math.cerp", Sig::Fixed(&[R, R, R], Some(Real))),
    (NibbleHigh, "bits.high_nibble", Sig::Fixed(&[I], Some(Int))),
    (NibbleLow, "bits.low_nibble", Sig::Fixed(&[I], Some(Int))),
    (ByteopsHigh, "bits.high_byte", Sig::Fixed(&[I], Some(Int))),
    (ByteopsLow, "bits.low_byte", Sig::Fixed(&[I], Some(Int))),
    (EndianSwap16, "bits.swap16", Sig::Fixed(&[I], Some(Int))),
    (EndianSwap32, "bits.swap32", Sig::Fixed(&[I], Some(Int))),
    (Nextpow2Of, "bits.next_pow2", Sig::Fixed(&[I], Some(Int))),
    (Ispow2Of, "bits.is_pow2", Sig::Fixed(&[I], Some(Bool))),
    (AlignUp, "bits.align_up", Sig::Fixed(&[I, I], Some(Int))),
    (AlignDown, "bits.align_down", Sig::Fixed(&[I, I], Some(Int))),
    (GraycodeEncode, "bits.gray", Sig::Fixed(&[I], Some(Int))),
    (GraycodeDecode, "bits.from_gray", Sig::Fixed(&[I], Some(Int))),
    (EanCheckDigit, "valid.ean_check_digit", Sig::Fixed(&[S], Some(Int))),
    (CardtypeOf, "valid.card_type", Sig::Fixed(&[S], Some(Str))),
    (HumidexOf, "weather.humidex", Sig::Fixed(&[R, R], Some(Real))),
    (PhFromConcentration, "chem.ph", Sig::Fixed(&[R], Some(Real))),
    (PhConcentration, "chem.concentration_from_ph", Sig::Fixed(&[R], Some(Real))),
    (SoundAdd, "music.add_decibels", Sig::Fixed(&[R, R], Some(Real))),
    (NoteFrequency, "music.note_frequency", Sig::Fixed(&[R], Some(Real))),
    (NoteCents, "music.cents", Sig::Fixed(&[R, R], Some(Real))),
    (ProbAnd, "stats.prob_and", Sig::Fixed(&[R, R], Some(Real))),
    (ProbOr, "stats.prob_or", Sig::Fixed(&[R, R], Some(Real))),
    (ProbInvert, "stats.prob_not", Sig::Fixed(&[R], Some(Real))),
    (OddsToProb, "stats.odds_to_prob", Sig::Fixed(&[R], Some(Real))),
    (OddsFromProb, "stats.prob_to_odds", Sig::Fixed(&[R], Some(Real))),
    (CollatzmaxPeak, "numbers.collatz_peak", Sig::Fixed(&[I], Some(Int))),
    (HappyIs, "numbers.is_happy", Sig::Fixed(&[I], Some(Bool))),
    (AliquotIsAbundant, "numbers.is_abundant", Sig::Fixed(&[I], Some(Bool))),
    (AliquotIsDeficient, "numbers.is_deficient", Sig::Fixed(&[I], Some(Bool))),
    (PolygonalNumber, "numbers.polygonal", Sig::Fixed(&[I, I], Some(Int))),
    (PronicNumber, "numbers.pronic", Sig::Fixed(&[I], Some(Int))),
    (PentagonalNumber, "numbers.pentagonal", Sig::Fixed(&[I], Some(Int))),
    (HexagonalNumber, "numbers.hexagonal", Sig::Fixed(&[I], Some(Int))),
    (StarNumber, "numbers.star", Sig::Fixed(&[I], Some(Int))),
    (LucasNumber, "numbers.lucas", Sig::Fixed(&[I], Some(Int))),
    (TribonacciNumber, "numbers.tribonacci", Sig::Fixed(&[I], Some(Int))),
    (PadovanNumber, "numbers.padovan", Sig::Fixed(&[I], Some(Int))),
    (PrimorialOf, "numbers.primorial", Sig::Fixed(&[I], Some(Int))),
    (PrimecountBelow, "numbers.prime_count", Sig::Fixed(&[I], Some(Int))),
    (PrevprimeBefore, "numbers.prev_prime", Sig::Fixed(&[I], Some(Int))),
    (CoprimeAre, "numbers.coprime", Sig::Fixed(&[I, I], Some(Bool))),
    (AmicableAre, "numbers.amicable", Sig::Fixed(&[I, I], Some(Bool))),
    (MultiGcd3, "math.gcd3", Sig::Fixed(&[I, I, I], Some(Int))),
    (MultiLcm3, "math.lcm3", Sig::Fixed(&[I, I, I], Some(Int))),
    (A1z26Encode, "encode.a1z26", Sig::Fixed(&[S], Some(Str))),
    (A1z26Decode, "encode.from_a1z26", Sig::Fixed(&[S], Some(Str))),
    (RevbitsOf, "bits.reverse", Sig::Fixed(&[I, I], Some(Int))),
    (LuminanceOf, "color.luminance", Sig::Fixed(&[S], Some(Real))),
    (ContrastRatio, "color.contrast", Sig::Fixed(&[S, S], Some(Real))),
    (SplitbillPerPerson, "finance.split_bill", Sig::Fixed(&[R, I], Some(Real))),
    (ElapsedPercent, "clock.elapsed_percent", Sig::Fixed(&[R, R], Some(Real))),

    // module "db" (SQLite)
    // ======== batch H1 ========
    (EaseInQuad, "ease.in_quad", Sig::Fixed(&[R], Some(Real))),
    (EaseOutQuad, "ease.out_quad", Sig::Fixed(&[R], Some(Real))),
    (EaseInOutQuad, "ease.in_out_quad", Sig::Fixed(&[R], Some(Real))),
    (EaseInCubic, "ease.in_cubic", Sig::Fixed(&[R], Some(Real))),
    (EaseOutCubic, "ease.out_cubic", Sig::Fixed(&[R], Some(Real))),
    (EaseInOutCubic, "ease.in_out_cubic", Sig::Fixed(&[R], Some(Real))),
    (EaseInQuart, "ease.in_quart", Sig::Fixed(&[R], Some(Real))),
    (EaseOutQuart, "ease.out_quart", Sig::Fixed(&[R], Some(Real))),
    (EaseInOutQuart, "ease.in_out_quart", Sig::Fixed(&[R], Some(Real))),
    (EaseInQuint, "ease.in_quint", Sig::Fixed(&[R], Some(Real))),
    (EaseOutQuint, "ease.out_quint", Sig::Fixed(&[R], Some(Real))),
    (EaseInOutQuint, "ease.in_out_quint", Sig::Fixed(&[R], Some(Real))),
    (EaseInSine, "ease.in_sine", Sig::Fixed(&[R], Some(Real))),
    (EaseOutSine, "ease.out_sine", Sig::Fixed(&[R], Some(Real))),
    (EaseInOutSine, "ease.in_out_sine", Sig::Fixed(&[R], Some(Real))),
    (EaseInExpo, "ease.in_expo", Sig::Fixed(&[R], Some(Real))),
    (EaseOutExpo, "ease.out_expo", Sig::Fixed(&[R], Some(Real))),
    (EaseInOutExpo, "ease.in_out_expo", Sig::Fixed(&[R], Some(Real))),
    (EaseInCirc, "ease.in_circ", Sig::Fixed(&[R], Some(Real))),
    (EaseOutCirc, "ease.out_circ", Sig::Fixed(&[R], Some(Real))),
    (EaseInOutCirc, "ease.in_out_circ", Sig::Fixed(&[R], Some(Real))),
    (EaseInBack, "ease.in_back", Sig::Fixed(&[R], Some(Real))),
    (EaseOutBack, "ease.out_back", Sig::Fixed(&[R], Some(Real))),
    (EaseInOutBack, "ease.in_out_back", Sig::Fixed(&[R], Some(Real))),
    (EaseInElastic, "ease.in_elastic", Sig::Fixed(&[R], Some(Real))),
    (EaseOutElastic, "ease.out_elastic", Sig::Fixed(&[R], Some(Real))),
    (EaseInOutElastic, "ease.in_out_elastic", Sig::Fixed(&[R], Some(Real))),
    (EaseInBounce, "ease.in_bounce", Sig::Fixed(&[R], Some(Real))),
    (EaseOutBounce, "ease.out_bounce", Sig::Fixed(&[R], Some(Real))),
    (EaseInOutBounce, "ease.in_out_bounce", Sig::Fixed(&[R], Some(Real))),
    (TrigHaversin, "math.haversin", Sig::Fixed(&[R], Some(Real))),
    (TrigVersin, "math.versin", Sig::Fixed(&[R], Some(Real))),
    (TrigCoversin, "math.coversin", Sig::Fixed(&[R], Some(Real))),
    (TrigExsec, "math.exsec", Sig::Fixed(&[R], Some(Real))),
    (TrigExcosec, "math.excosec", Sig::Fixed(&[R], Some(Real))),
    (TrigCrd, "math.chord", Sig::Fixed(&[R], Some(Real))),
    (SpecialStirling, "math.stirling", Sig::Fixed(&[R], Some(Real))),
    (SpecialLogit, "math.logit", Sig::Fixed(&[R], Some(Real))),
    (SpecialSoftplus, "math.softplus", Sig::Fixed(&[R], Some(Real))),
    (SpecialGudermann, "math.gudermannian", Sig::Fixed(&[R], Some(Real))),
    (PolarX, "vec.polar_to_x", Sig::Fixed(&[R, R], Some(Real))),
    (PolarY, "vec.polar_to_y", Sig::Fixed(&[R, R], Some(Real))),
    (PolarR, "vec.polar_to_r", Sig::Fixed(&[R, R], Some(Real))),
    (PolarAngle, "vec.polar_to_angle", Sig::Fixed(&[R, R], Some(Real))),
    (TransformRotX, "vec.rotate_x", Sig::Fixed(&[R, R, R], Some(Real))),
    (TransformRotY, "vec.rotate_y", Sig::Fixed(&[R, R, R], Some(Real))),

    // ======== batch H2 ========
    (ChemMolarity, "chem.molarity", Sig::Fixed(&[R, R], Some(Real))),
    (ChemMoles, "chem.moles", Sig::Fixed(&[R, R], Some(Real))),
    (ChemMass, "chem.mass", Sig::Fixed(&[R, R], Some(Real))),
    (ChemDilution, "chem.dilution", Sig::Fixed(&[R, R, R], Some(Real))),
    (ChemPoh, "chem.poh", Sig::Fixed(&[R], Some(Real))),
    (ChemPercentYield, "chem.percent_yield", Sig::Fixed(&[R, R], Some(Real))),
    (ChemGasPressure, "chem.gas_pressure", Sig::Fixed(&[R, R, R], Some(Real))),
    (ChemDensity, "chem.density", Sig::Fixed(&[R, R], Some(Real))),
    (ChemAtoms, "chem.atoms", Sig::Fixed(&[R], Some(Real))),
    (ChemMolesFromAtoms, "chem.moles_from_atoms", Sig::Fixed(&[R], Some(Real))),
    (ElecPower, "elec.power", Sig::Fixed(&[R, R], Some(Real))),
    (ElecEnergy, "elec.energy", Sig::Fixed(&[R, R], Some(Real))),
    (ElecChargeCap, "elec.capacitor_charge", Sig::Fixed(&[R, R], Some(Real))),
    (ElecInductorEnergy, "elec.inductor_energy", Sig::Fixed(&[R, R], Some(Real))),
    (ElecRcTime, "elec.rc_time", Sig::Fixed(&[R, R], Some(Real))),
    (ElecReactanceC, "elec.reactance_c", Sig::Fixed(&[R, R], Some(Real))),
    (ElecReactanceL, "elec.reactance_l", Sig::Fixed(&[R, R], Some(Real))),
    (ElecResonance, "elec.resonance", Sig::Fixed(&[R, R], Some(Real))),
    (Fin2Cagr, "finance.cagr", Sig::Fixed(&[R, R, I], Some(Real))),
    (Fin2Pv, "finance.pv", Sig::Fixed(&[R, R, I], Some(Real))),
    (Fin2Fv, "finance.fv", Sig::Fixed(&[R, R, I], Some(Real))),
    (Fin2EffectiveRate, "finance.effective_rate", Sig::Fixed(&[R, I], Some(Real))),
    (Fin2RealReturn, "finance.real_return", Sig::Fixed(&[R, R], Some(Real))),
    (Fin2DebtRatio, "finance.debt_ratio", Sig::Fixed(&[R, R], Some(Real))),
    (Fin2CurrentRatio, "finance.current_ratio", Sig::Fixed(&[R, R], Some(Real))),
    (Fin2Roe, "finance.roe", Sig::Fixed(&[R, R], Some(Real))),
    (Fin2Eps, "finance.eps", Sig::Fixed(&[R, R], Some(Real))),
    (Fin2PeRatio, "finance.pe_ratio", Sig::Fixed(&[R, R], Some(Real))),
    (H2Bsa, "health.bsa", Sig::Fixed(&[R, R], Some(Real))),
    (H2WaistHip, "health.waist_hip", Sig::Fixed(&[R, R], Some(Real))),
    (H2TargetHr, "health.target_hr", Sig::Fixed(&[R, R], Some(Real))),
    (H2CaloriesWalk, "health.calories_walking", Sig::Fixed(&[R, R], Some(Real))),
    (H2CaloriesRun, "health.calories_running", Sig::Fixed(&[R, R], Some(Real))),
    (H2Vo2max, "health.vo2max", Sig::Fixed(&[R, R], Some(Real))),
    (MusicSemitonesBetween, "music.semitones_between", Sig::Fixed(&[R, R], Some(Real))),
    (MusicTranspose, "music.transpose", Sig::Fixed(&[R, R], Some(Real))),
    (MusicBpmToHz, "music.bpm_to_hz", Sig::Fixed(&[R], Some(Real))),
    (MusicHzToBpm, "music.hz_to_bpm", Sig::Fixed(&[R], Some(Real))),
    (MusicCentsToRatio, "music.cents_to_ratio", Sig::Fixed(&[R], Some(Real))),
    (MusicRatioToCents, "music.ratio_to_cents", Sig::Fixed(&[R], Some(Real))),
    (SpaceGravForce, "physics.gravity_force", Sig::Fixed(&[R, R, R], Some(Real))),
    (SpaceSchwarzschild, "physics.schwarzschild", Sig::Fixed(&[R], Some(Real))),
    (SpaceOrbitalVel, "physics.orbital_velocity", Sig::Fixed(&[R, R], Some(Real))),
    (SpaceSurfaceGravity, "physics.surface_gravity", Sig::Fixed(&[R, R], Some(Real))),
    (OpticsMagnification, "physics.magnification", Sig::Fixed(&[R, R], Some(Real))),
    (OpticsFocalRadius, "physics.focal_from_radius", Sig::Fixed(&[R], Some(Real))),
    (OpticsLensPower, "physics.optical_power", Sig::Fixed(&[R], Some(Real))),
    (OpticsSnell, "physics.snell", Sig::Fixed(&[R, R, R], Some(Real))),
    (Prob2Binomial, "stats.binomial_pmf", Sig::Fixed(&[I, I, R], Some(Real))),
    (Prob2Poisson, "stats.poisson_pmf", Sig::Fixed(&[I, R], Some(Real))),
    (Prob2NormalCdf, "stats.normal_cdf", Sig::Fixed(&[R], Some(Real))),
    (Prob2NormalPdf, "stats.normal_pdf", Sig::Fixed(&[R], Some(Real))),
    (RpgDamage, "gwgame.damage", Sig::Fixed(&[R, R], Some(Real))),
    (RpgXpForLevel, "gwgame.xp_for_level", Sig::Fixed(&[I], Some(Int))),
    (RpgLevelFromXp, "gwgame.level_from_xp", Sig::Fixed(&[I], Some(Int))),
    (RpgCrit, "gwgame.crit", Sig::Fixed(&[R, R], Some(Real))),
    (RpgHitChance, "gwgame.hit_chance", Sig::Fixed(&[R, R], Some(Real))),
    (Phys2EnergyMass, "physics.energy_mass", Sig::Fixed(&[R], Some(Real))),
    (Phys2PhotonEnergy, "physics.photon_energy", Sig::Fixed(&[R], Some(Real))),
    (Phys2DeBroglie, "physics.de_broglie", Sig::Fixed(&[R], Some(Real))),
    (Phys2Coulomb, "physics.coulomb", Sig::Fixed(&[R, R, R], Some(Real))),
    (Stats2Cv, "stats.coefficient_variation", Sig::Fixed(&[R, R], Some(Real))),
    (Stats2Se, "stats.standard_error", Sig::Fixed(&[R, I], Some(Real))),
    (Stats2Margin, "stats.margin_error", Sig::Fixed(&[R, I, R], Some(Real))),
    (MapMercatorY, "geo.mercator_y", Sig::Fixed(&[R], Some(Real))),
    (MapTileX, "geo.tile_x", Sig::Fixed(&[R, I], Some(Int))),
    (MapTileY, "geo.tile_y", Sig::Fixed(&[R, I], Some(Int))),
    (Date2DayOfYear, "clock.day_of_year", Sig::Fixed(&[I, I, I], Some(Int))),
    (Date2Zeller, "clock.weekday_number", Sig::Fixed(&[I, I, I], Some(Int))),
    (Date2DaysInYear, "clock.days_in_year", Sig::Fixed(&[I], Some(Int))),
    (Wave2Angular, "physics.angular_frequency", Sig::Fixed(&[R], Some(Real))),
    (Wave2Period, "physics.period", Sig::Fixed(&[R], Some(Real))),
    (Wave2Frequency, "physics.frequency", Sig::Fixed(&[R], Some(Real))),
    (LightTimeToTravel, "physics.light_time", Sig::Fixed(&[R], Some(Real))),
    (Sound2DistFromDelay, "physics.sound_distance", Sig::Fixed(&[R], Some(Real))),
    (Sound2TimeForDist, "physics.sound_time", Sig::Fixed(&[R], Some(Real))),

    (ModelLoad, "model.load", Sig::Fixed(&[S], Some(Int))),
    (ModelNew, "model.new", Sig::Fixed(&[], Some(Int))),
    (ModelTriangle, "model.triangle", Sig::Fixed(&[I, R, R, R, R, R, R, R, R, R, S], None)),
    (ModelDraw, "model.draw", Sig::Fixed(&[I, R, R, R, R], None)),
    (ModelColor, "model.color", Sig::Fixed(&[I, S], None)),
    (ModelTriangles, "model.triangles", Sig::Fixed(&[I], Some(Int))),
    (ModelWidth, "model.width", Sig::Fixed(&[I], Some(Real))),
    (ModelHeight, "model.height", Sig::Fixed(&[I], Some(Real))),
    (ModelDepth, "model.depth", Sig::Fixed(&[I], Some(Real))),
    (ModelCenter, "model.center", Sig::Fixed(&[I], None)),

    (DbOpen, "db.open", Sig::Fixed(&[S], Some(Int))),
    (DbRun, "db.run", Sig::Fixed(&[I, S], Some(Int))),
    (DbValue, "db.value", Sig::Fixed(&[I, S], Some(Str))),
    (DbQuery, "db.query", Sig::Fixed(&[I, S], Some(Str))),
    (DbClose, "db.close", Sig::Fixed(&[I], None)),

    // module "serve" (HTTP server)
    (ServeStart, "serve.start", Sig::Fixed(&[I], Some(Int))),
    (ServeWait, "serve.wait", Sig::Fixed(&[I], Some(Str))),
    (ServeReply, "serve.reply", Sig::Fixed(&[I, I, S], None)),
    (ServeStop, "serve.stop", Sig::Fixed(&[I], None)),
    (ServeReplyAs, "serve.reply_as", Sig::Fixed(&[I, I, S, S], None)),
    (ServeFile, "serve.file", Sig::Fixed(&[I, S, S], None)),

    // module "proc" (background processes)
    (ProcStart, "proc.start", Sig::Fixed(&[S], Some(Int))),
    (ProcDone, "proc.done", Sig::Fixed(&[I], Some(Bool))),
    (ProcWait, "proc.wait", Sig::Fixed(&[I], Some(Str))),
    (ProcKill, "proc.kill", Sig::Fixed(&[I], None)),

    // module "gtq" (immediate-mode GUI)
    (GtqPanel, "gtq.panel", Sig::Fixed(&[R, R, R, R, S], None)),
    (GtqLabel, "gtq.label", Sig::Fixed(&[R, R, S, S], None)),
    (GtqButton, "gtq.button", Sig::Fixed(&[R, R, R, R, S], Some(Bool))),
    (GtqCheckbox, "gtq.checkbox", Sig::Fixed(&[R, R, S, Bool], Some(Bool))),
    (GtqSlider, "gtq.slider", Sig::Fixed(&[R, R, R, R, R, R], Some(Real))),
    (GtqRadio, "gtq.radio", Sig::Fixed(&[R, R, S, Bool], Some(Bool))),
    (GtqToggle, "gtq.toggle", Sig::Fixed(&[R, R, S, Bool], Some(Bool))),
    (GtqProgress, "gtq.progress", Sig::Fixed(&[R, R, R, R, R], None)),
    (GtqSeparator, "gtq.separator", Sig::Fixed(&[R, R, R], None)),
    (GtqGroupbox, "gtq.groupbox", Sig::Fixed(&[R, R, R, R, S], None)),
    (GtqSpinbox, "gtq.spinbox", Sig::Fixed(&[R, R, R, R, R, R], Some(Real))),
    (GtqSelector, "gtq.selector", Sig::Fixed(&[R, R, R, S, I], Some(Int))),
    (GtqTextbox, "gtq.textbox", Sig::Fixed(&[R, R, R, R, S], Some(Str))),
    (GtqPassword, "gtq.password", Sig::Fixed(&[R, R, R, R, S], Some(Str))),
    (GtqTextarea, "gtq.textarea", Sig::Fixed(&[R, R, R, R, S], Some(Str))),
    (GtqListbox, "gtq.listbox", Sig::Flexible { function: true }),
    (GtqTable, "gtq.table", Sig::Flexible { function: true }),
    (GtqActivated, "gtq.activated", Sig::Fixed(&[], Some(Bool))),
    (GtqMenubar, "gtq.menubar", Sig::Flexible { function: true }),
    (GtqContextMenu, "gtq.context_menu", Sig::Flexible { function: true }),
    (GtqOpenFile, "gtq.open_file", Sig::Fixed(&[S, S], Some(Str))),
    (GtqSaveFile, "gtq.save_file", Sig::Fixed(&[S, S, S], Some(Str))),
    (GtqChooseFolder, "gtq.choose_folder", Sig::Fixed(&[S], Some(Str))),
    (GtqChooseColor, "gtq.choose_color", Sig::Fixed(&[S], Some(Str))),
    (GtqColumn, "gtq.column", Sig::Fixed(&[R, R, R, R], None)),
    (GtqRow, "gtq.row", Sig::Fixed(&[R], Some(Real))),
    (GtqColumnX, "gtq.column_x", Sig::Fixed(&[], Some(Real))),
    (GtqColumnW, "gtq.column_w", Sig::Fixed(&[], Some(Real))),
    (GtqFormText, "gtq.form_text", Sig::Fixed(&[S, S], Some(Str))),
    (GtqFormPassword, "gtq.form_password", Sig::Fixed(&[S, S], Some(Str))),
    (GtqWindow, "gtq.window", Sig::Fixed(&[I, I, S], Some(Int))),
    (GtqUse, "gtq.use", Sig::Fixed(&[I], None)),
    (GtqIsOpen, "gtq.is_open", Sig::Fixed(&[I], Some(Bool))),
    (GtqClose, "gtq.close", Sig::Fixed(&[I], None)),
    (GtqSubmitted, "gtq.submitted", Sig::Fixed(&[], Some(Bool))),
    (GtqTheme, "gtq.theme", Sig::Fixed(&[S], None)),
    (GtqThemeColor, "gtq.theme_color", Sig::Fixed(&[S], Some(Str))),
    (Screenshot, "screenshot", Sig::Fixed(&[S], None)),
    (GtqVslider, "gtq.vslider", Sig::Fixed(&[R, R, R, R, R, R], Some(Real))),
    (GtqHovered, "gtq.hovered", Sig::Fixed(&[R, R, R, R], Some(Bool))),
    (GtqClicked, "gtq.clicked", Sig::Fixed(&[R, R, R, R], Some(Bool))),
    // gtq batch G: pure colour helpers
    (GtqLighten, "gtq.lighten", Sig::Fixed(&[S, R], Some(Str))),
    (GtqDarken, "gtq.darken", Sig::Fixed(&[S, R], Some(Str))),
    (GtqMix, "gtq.mix", Sig::Fixed(&[S, S, R], Some(Str))),
    (GtqGrayscale, "gtq.grayscale", Sig::Fixed(&[S], Some(Str))),
    (GtqInvert, "gtq.invert", Sig::Fixed(&[S], Some(Str))),
    (GtqComplement, "gtq.complement", Sig::Fixed(&[S], Some(Str))),
    (GtqTint, "gtq.tint", Sig::Fixed(&[S, R], Some(Str))),
    (GtqShade, "gtq.shade", Sig::Fixed(&[S, R], Some(Str))),
    (GtqContrastColor, "gtq.contrast_color", Sig::Fixed(&[S], Some(Str))),
    (GtqFromRgb, "gtq.from_rgb", Sig::Fixed(&[I, I, I], Some(Str))),
    (GtqFromHsl, "gtq.from_hsl", Sig::Fixed(&[R, R, R], Some(Str))),
    (GtqHueShift, "gtq.hue_shift", Sig::Fixed(&[S, R], Some(Str))),
    (GtqSaturate, "gtq.saturate", Sig::Fixed(&[S, R], Some(Str))),
    (GtqDesaturate, "gtq.desaturate", Sig::Fixed(&[S, R], Some(Str))),
    (GtqWithRed, "gtq.with_red", Sig::Fixed(&[S, I], Some(Str))),
    (GtqWithGreen, "gtq.with_green", Sig::Fixed(&[S, I], Some(Str))),
    (GtqWithBlue, "gtq.with_blue", Sig::Fixed(&[S, I], Some(Str))),
    (GtqBrighten, "gtq.brighten", Sig::Fixed(&[S, R], Some(Str))),
    (GtqDim, "gtq.dim", Sig::Fixed(&[S, R], Some(Str))),
    (GtqMute, "gtq.mute", Sig::Fixed(&[S, R], Some(Str))),
    (GtqRedOf, "gtq.red_of", Sig::Fixed(&[S], Some(Int))),
    (GtqGreenOf, "gtq.green_of", Sig::Fixed(&[S], Some(Int))),
    (GtqBlueOf, "gtq.blue_of", Sig::Fixed(&[S], Some(Int))),
    (GtqLuminanceOf, "gtq.luminance_of", Sig::Fixed(&[S], Some(Real))),
    (GtqIsDark, "gtq.is_dark", Sig::Fixed(&[S], Some(Bool))),
    // gtq batch G: pure layout helpers
    (GtqRowX, "gtq.row_x", Sig::Fixed(&[R, I, R, R], Some(Real))),
    (GtqColY, "gtq.col_y", Sig::Fixed(&[R, I, R, R], Some(Real))),
    (GtqGridX, "gtq.grid_x", Sig::Fixed(&[R, I, R, R], Some(Real))),
    (GtqGridY, "gtq.grid_y", Sig::Fixed(&[R, I, R, R], Some(Real))),
    (GtqCenterX, "gtq.center_x", Sig::Fixed(&[R, R, R], Some(Real))),
    (GtqCenterY, "gtq.center_y", Sig::Fixed(&[R, R, R], Some(Real))),
    (GtqRightX, "gtq.right_x", Sig::Fixed(&[R, R, R, R], Some(Real))),
    (GtqBottomY, "gtq.bottom_y", Sig::Fixed(&[R, R, R, R], Some(Real))),
    (GtqFitW, "gtq.fit_w", Sig::Fixed(&[R, I, R], Some(Real))),
    (GtqFitH, "gtq.fit_h", Sig::Fixed(&[R, I, R], Some(Real))),
    (GtqAspectW, "gtq.aspect_w", Sig::Fixed(&[R, R], Some(Real))),
    (GtqAspectH, "gtq.aspect_h", Sig::Fixed(&[R, R], Some(Real))),
    (GtqLerpPos, "gtq.lerp_pos", Sig::Fixed(&[R, R, R], Some(Real))),
    (GtqRemap, "gtq.remap", Sig::Fixed(&[R, R, R, R, R], Some(Real))),
    (GtqSnap, "gtq.snap", Sig::Fixed(&[R, R], Some(Real))),
    (GtqGolden, "gtq.golden", Sig::Fixed(&[R], Some(Real))),
    (GtqPadIn, "gtq.pad_in", Sig::Fixed(&[R, R], Some(Real))),
    (GtqInsetW, "gtq.inset_w", Sig::Fixed(&[R, R], Some(Real))),
    (GtqDistribute, "gtq.distribute", Sig::Fixed(&[R, I, I], Some(Real))),
    (GtqSpanEnd, "gtq.span_end", Sig::Fixed(&[R, I, R, R], Some(Real))),
    (GtqScaleAt, "gtq.scale_at", Sig::Fixed(&[R, R, R], Some(Real))),
    (GtqWrapIndex, "gtq.wrap_index", Sig::Fixed(&[I, I], Some(Int))),
    (GtqClampPos, "gtq.clamp_pos", Sig::Fixed(&[R, R, R], Some(Real))),
    (GtqCellX, "gtq.cell_x", Sig::Fixed(&[R, I, R], Some(Real))),
    (GtqCellY, "gtq.cell_y", Sig::Fixed(&[R, I, R], Some(Real))),
    // gtq batch G: vector icons
    (GtqIcon, "gtq.icon", Sig::Fixed(&[R, R, R, S, S], None)),
    (GtqIcCheck, "gtq.ic_check", Sig::Fixed(&[R, R, R, S], None)),
    (GtqIcClose, "gtq.ic_close", Sig::Fixed(&[R, R, R, S], None)),
    (GtqIcPlus, "gtq.ic_plus", Sig::Fixed(&[R, R, R, S], None)),
    (GtqIcMinus, "gtq.ic_minus", Sig::Fixed(&[R, R, R, S], None)),
    (GtqIcUp, "gtq.ic_up", Sig::Fixed(&[R, R, R, S], None)),
    (GtqIcDown, "gtq.ic_down", Sig::Fixed(&[R, R, R, S], None)),
    (GtqIcLeft, "gtq.ic_left", Sig::Fixed(&[R, R, R, S], None)),
    (GtqIcRight, "gtq.ic_right", Sig::Fixed(&[R, R, R, S], None)),
    (GtqIcChevronUp, "gtq.ic_chevron_up", Sig::Fixed(&[R, R, R, S], None)),
    (GtqIcChevronDown, "gtq.ic_chevron_down", Sig::Fixed(&[R, R, R, S], None)),
    (GtqIcChevronLeft, "gtq.ic_chevron_left", Sig::Fixed(&[R, R, R, S], None)),
    (GtqIcChevronRight, "gtq.ic_chevron_right", Sig::Fixed(&[R, R, R, S], None)),
    (GtqIcMenu, "gtq.ic_menu", Sig::Fixed(&[R, R, R, S], None)),
    (GtqIcKebab, "gtq.ic_kebab", Sig::Fixed(&[R, R, R, S], None)),
    (GtqIcGear, "gtq.ic_gear", Sig::Fixed(&[R, R, R, S], None)),
    (GtqIcHome, "gtq.ic_home", Sig::Fixed(&[R, R, R, S], None)),
    (GtqIcSearch, "gtq.ic_search", Sig::Fixed(&[R, R, R, S], None)),
    (GtqIcHeart, "gtq.ic_heart", Sig::Fixed(&[R, R, R, S], None)),
    (GtqIcStar, "gtq.ic_star", Sig::Fixed(&[R, R, R, S], None)),
    (GtqIcUser, "gtq.ic_user", Sig::Fixed(&[R, R, R, S], None)),
    (GtqIcBell, "gtq.ic_bell", Sig::Fixed(&[R, R, R, S], None)),
    (GtqIcMail, "gtq.ic_mail", Sig::Fixed(&[R, R, R, S], None)),
    (GtqIcTrash, "gtq.ic_trash", Sig::Fixed(&[R, R, R, S], None)),
    (GtqIcPencil, "gtq.ic_pencil", Sig::Fixed(&[R, R, R, S], None)),
    (GtqIcSave, "gtq.ic_save", Sig::Fixed(&[R, R, R, S], None)),
    (GtqIcFolder, "gtq.ic_folder", Sig::Fixed(&[R, R, R, S], None)),
    (GtqIcFile, "gtq.ic_file", Sig::Fixed(&[R, R, R, S], None)),
    (GtqIcPlay, "gtq.ic_play", Sig::Fixed(&[R, R, R, S], None)),
    (GtqIcPause, "gtq.ic_pause", Sig::Fixed(&[R, R, R, S], None)),
    (GtqIcStop, "gtq.ic_stop", Sig::Fixed(&[R, R, R, S], None)),
    (GtqIcNext, "gtq.ic_next", Sig::Fixed(&[R, R, R, S], None)),
    (GtqIcPrev, "gtq.ic_prev", Sig::Fixed(&[R, R, R, S], None)),
    (GtqIcVolume, "gtq.ic_volume", Sig::Fixed(&[R, R, R, S], None)),
    (GtqIcMute, "gtq.ic_mute", Sig::Fixed(&[R, R, R, S], None)),
    (GtqIcWifi, "gtq.ic_wifi", Sig::Fixed(&[R, R, R, S], None)),
    (GtqIcBattery, "gtq.ic_battery", Sig::Fixed(&[R, R, R, S], None)),
    (GtqIcLock, "gtq.ic_lock", Sig::Fixed(&[R, R, R, S], None)),
    (GtqIcUnlock, "gtq.ic_unlock", Sig::Fixed(&[R, R, R, S], None)),
    (GtqIcEye, "gtq.ic_eye", Sig::Fixed(&[R, R, R, S], None)),
    (GtqIcEyeOff, "gtq.ic_eye_off", Sig::Fixed(&[R, R, R, S], None)),
    (GtqIcCalendar, "gtq.ic_calendar", Sig::Fixed(&[R, R, R, S], None)),
    (GtqIcClock, "gtq.ic_clock", Sig::Fixed(&[R, R, R, S], None)),
    (GtqIcPin, "gtq.ic_pin", Sig::Fixed(&[R, R, R, S], None)),
    (GtqIcTag, "gtq.ic_tag", Sig::Fixed(&[R, R, R, S], None)),
    (GtqIcFlag, "gtq.ic_flag", Sig::Fixed(&[R, R, R, S], None)),
    (GtqIcBookmark, "gtq.ic_bookmark", Sig::Fixed(&[R, R, R, S], None)),
    (GtqIcDownload, "gtq.ic_download", Sig::Fixed(&[R, R, R, S], None)),
    (GtqIcUpload, "gtq.ic_upload", Sig::Fixed(&[R, R, R, S], None)),
    (GtqIcRefresh, "gtq.ic_refresh", Sig::Fixed(&[R, R, R, S], None)),
    // gtq batch G: more widgets (display)
    (GtqCard, "gtq.card", Sig::Fixed(&[R, R, R, R, S], None)),
    (GtqCardHeader, "gtq.card_header", Sig::Fixed(&[R, R, R, S], None)),
    (GtqBadge, "gtq.badge", Sig::Fixed(&[R, R, S, S], None)),
    (GtqChip, "gtq.chip", Sig::Fixed(&[R, R, S, S], None)),
    (GtqPill, "gtq.pill", Sig::Fixed(&[R, R, S, S], None)),
    (GtqAvatar, "gtq.avatar", Sig::Fixed(&[R, R, R, S, S], None)),
    (GtqStatusDot, "gtq.status_dot", Sig::Fixed(&[R, R, S], None)),
    (GtqVdivider, "gtq.vdivider", Sig::Fixed(&[R, R, R], None)),
    (GtqTooltip, "gtq.tooltip", Sig::Fixed(&[R, R, S], None)),
    (GtqToast, "gtq.toast", Sig::Fixed(&[R, R, R, S, S], None)),
    (GtqGauge, "gtq.gauge", Sig::Fixed(&[R, R, R, R, R], None)),
    (GtqMeter, "gtq.meter", Sig::Fixed(&[R, R, R, R, R, S], None)),
    (GtqSpinner, "gtq.spinner", Sig::Fixed(&[R, R, R, R], None)),
    (GtqTitlebar, "gtq.titlebar", Sig::Fixed(&[R, R, R, S], None)),
    (GtqStatusbar, "gtq.statusbar", Sig::Fixed(&[R, R, R, S], None)),
    (GtqToolbar, "gtq.toolbar", Sig::Fixed(&[R, R, R, R], None)),
    (GtqBreadcrumb, "gtq.breadcrumb", Sig::Fixed(&[R, R, S], None)),
    (GtqKbd, "gtq.kbd", Sig::Fixed(&[R, R, S], None)),
    (GtqProgressRing, "gtq.progress_ring", Sig::Fixed(&[R, R, R, R, R], None)),
    (GtqSkeleton, "gtq.skeleton", Sig::Fixed(&[R, R, R, R], None)),
    (GtqImagePlaceholder, "gtq.image_placeholder", Sig::Fixed(&[R, R, R, R], None)),
    (GtqRibbon, "gtq.ribbon", Sig::Fixed(&[R, R, S, S], None)),
    (GtqNote, "gtq.note", Sig::Fixed(&[R, R, R, R, S], None)),
    (GtqBar, "gtq.bar", Sig::Fixed(&[R, R, R, R, S], None)),
    // gtq batch G: more widgets (interactive)
    (GtqIconButton, "gtq.icon_button", Sig::Fixed(&[R, R, R, S], Some(Bool))),
    (GtqLink, "gtq.link", Sig::Fixed(&[R, R, S], Some(Bool))),
    (GtqSwitch, "gtq.switch", Sig::Fixed(&[R, R, Bool], Some(Bool))),
    (GtqStepper, "gtq.stepper", Sig::Fixed(&[R, R, I, I, I], Some(Int))),
    (GtqSegmented, "gtq.segmented", Sig::Fixed(&[R, R, R, S, I], Some(Int))),
    (GtqTabs, "gtq.tabs", Sig::Fixed(&[R, R, R, S, I], Some(Int))),
    (GtqNumberbox, "gtq.numberbox", Sig::Fixed(&[R, R, R, R], Some(Real))),
    (GtqListItem, "gtq.list_item", Sig::Fixed(&[R, R, R, S, Bool], Some(Bool))),
    (GtqMenuItem, "gtq.menu_item", Sig::Fixed(&[R, R, R, S], Some(Bool))),
    (GtqAccordion, "gtq.accordion", Sig::Fixed(&[R, R, R, S, Bool], Some(Bool))),
    (GtqRating, "gtq.rating", Sig::Fixed(&[R, R, I], Some(Int))),
    (GtqColorSwatch, "gtq.color_swatch", Sig::Fixed(&[R, R, R, S], Some(Bool))),
    (GtqChipClose, "gtq.chip_close", Sig::Fixed(&[R, R, S, S], Some(Bool))),
    (GtqFab, "gtq.fab", Sig::Fixed(&[R, R, R, S], Some(Bool))),
    (GtqPagination, "gtq.pagination", Sig::Fixed(&[R, R, I, I], Some(Int))),
    (GtqButtonPrimary, "gtq.button_primary", Sig::Fixed(&[R, R, R, R, S, S], Some(Bool))),
    (GtqButtonGhost, "gtq.button_ghost", Sig::Fixed(&[R, R, R, R, S], Some(Bool))),
    (GtqKnob, "gtq.knob", Sig::Fixed(&[R, R, R, R, R, R], Some(Real))),
    (GtqScrollbarV, "gtq.scrollbar_v", Sig::Fixed(&[R, R, R, R, R], Some(Real))),
    (GtqDropdown, "gtq.dropdown", Sig::Fixed(&[R, R, R, S, I], Some(Int))),
    (GtqCheckboxCard, "gtq.checkbox_card", Sig::Fixed(&[R, R, R, S, Bool], Some(Bool))),
    (GtqToggleIcon, "gtq.toggle_icon", Sig::Fixed(&[R, R, R, S, Bool], Some(Bool))),
    (GtqTextButton, "gtq.text_button", Sig::Fixed(&[R, R, S, S], Some(Bool))),
    (GtqSliderMini, "gtq.slider_mini", Sig::Fixed(&[R, R, R, R], Some(Real))),
    (GtqStepperF, "gtq.stepper_f", Sig::Fixed(&[R, R, R, R, R, R], Some(Real))),
    (GtqCloseButton, "gtq.close_button", Sig::Fixed(&[R, R, R], Some(Bool))),
    // module "net" (rich HTTP client)
    (NetRequest, "net.request", Sig::Fixed(&[S, S, S], Some(Str))),
    (NetSend, "net.send", Sig::Fixed(&[S, S, S, S, S], Some(Str))),
    (NetStatus, "net.status", Sig::Fixed(&[S, S], Some(Int))),
    (NetHeader, "net.header", Sig::Fixed(&[S, S], Some(Str))),
    (NetOk, "net.ok", Sig::Fixed(&[S], Some(Bool))),
    (NetHost, "net.host", Sig::Fixed(&[S], Some(Str))),
    (NetPath, "net.path", Sig::Fixed(&[S], Some(Str))),
    (NetQuery, "net.query", Sig::Fixed(&[S, S], Some(Str))),
    // unicode-aware string operations
    (UnicodeUpper, "unicode.upper", Sig::Fixed(&[S], Some(Str))),
    (UnicodeLower, "unicode.lower", Sig::Fixed(&[S], Some(Str))),
    (UnicodeReverse, "unicode.reverse", Sig::Fixed(&[S], Some(Str))),
    (UnicodeTrim, "unicode.trim", Sig::Fixed(&[S], Some(Str))),
    (UnicodeIsLetter, "unicode.is_letter", Sig::Fixed(&[S], Some(Bool))),
    (UnicodeIsDigit, "unicode.is_digit", Sig::Fixed(&[S], Some(Bool))),
    (UnicodeIsSpace, "unicode.is_space", Sig::Fixed(&[S], Some(Bool))),
    (UnicodeIsUpper, "unicode.is_upper", Sig::Fixed(&[S], Some(Bool))),
    // module "gwgame" (2D game toolkit)
    (GwgAabb, "gwgame.aabb", Sig::Fixed(&[R, R, R, R, R, R, R, R], Some(Bool))),
    (GwgHitCircle, "gwgame.hit_circle", Sig::Fixed(&[R, R, R, R, R, R], Some(Bool))),
    (GwgPointIn, "gwgame.point_in", Sig::Fixed(&[R, R, R, R, R, R], Some(Bool))),
    (GwgDistance, "gwgame.distance", Sig::Fixed(&[R, R, R, R], Some(Real))),
    (GwgDirection, "gwgame.direction", Sig::Fixed(&[R, R, R, R], Some(Real))),
    (GwgMoveToward, "gwgame.move_toward", Sig::Fixed(&[R, R, R], Some(Real))),
    (GwgWrap, "gwgame.wrap", Sig::Fixed(&[R, R, R], Some(Real))),
    (GwgLerp, "gwgame.lerp", Sig::Fixed(&[R, R, R], Some(Real))),
    (GwgVx, "gwgame.vx", Sig::Fixed(&[R, R], Some(Real))),
    (GwgVy, "gwgame.vy", Sig::Fixed(&[R, R], Some(Real))),
    (GwgOverlap, "gwgame.overlap", Sig::Fixed(&[R, R, R, R], Some(Real))),
    (GwgSign, "gwgame.sign", Sig::Fixed(&[R], Some(Int))),
    (GwgSnap, "gwgame.snap", Sig::Fixed(&[R, R], Some(Real))),
    (GwgCell, "gwgame.cell", Sig::Fixed(&[R, R], Some(Int))),
    (GwgBounce, "gwgame.bounce", Sig::Fixed(&[R, R, R, R], Some(Real))),
    (GwgClampf, "gwgame.clampf", Sig::Fixed(&[R, R, R], Some(Real))),
    (GwgAngleDiff, "gwgame.angle_diff", Sig::Fixed(&[R, R], Some(Real))),
    (GwgReached, "gwgame.reached", Sig::Fixed(&[R, R, R], Some(Bool))),
    (GwgAxis, "gwgame.axis", Sig::Fixed(&[S, S], Some(Int))),
    (GwgKey, "gwgame.key", Sig::Fixed(&[S], Some(Bool))),
    (GwgSprite, "gwgame.sprite", Sig::Fixed(&[R, R, R, R, S], None)),
    (GwgTile, "gwgame.tile", Sig::Fixed(&[R, R, R, S], None)),
    // module "grad" (reverse-mode automatic differentiation)
    (GradVar, "grad.var", Sig::Fixed(&[R], Some(Int))),
    (GradConst, "grad.const", Sig::Fixed(&[R], Some(Int))),
    (GradAdd, "grad.add", Sig::Fixed(&[I, I], Some(Int))),
    (GradSub, "grad.sub", Sig::Fixed(&[I, I], Some(Int))),
    (GradMul, "grad.mul", Sig::Fixed(&[I, I], Some(Int))),
    (GradDiv, "grad.div", Sig::Fixed(&[I, I], Some(Int))),
    (GradNeg, "grad.neg", Sig::Fixed(&[I], Some(Int))),
    (GradPow, "grad.pow", Sig::Fixed(&[I, R], Some(Int))),
    (GradExp, "grad.exp", Sig::Fixed(&[I], Some(Int))),
    (GradLn, "grad.ln", Sig::Fixed(&[I], Some(Int))),
    (GradSin, "grad.sin", Sig::Fixed(&[I], Some(Int))),
    (GradCos, "grad.cos", Sig::Fixed(&[I], Some(Int))),
    (GradTanh, "grad.tanh", Sig::Fixed(&[I], Some(Int))),
    (GradSigmoid, "grad.sigmoid", Sig::Fixed(&[I], Some(Int))),
    (GradRelu, "grad.relu", Sig::Fixed(&[I], Some(Int))),
    (GradValue, "grad.value", Sig::Fixed(&[I], Some(Real))),
    (GradBackward, "grad.backward", Sig::Fixed(&[I], None)),
    (GradGrad, "grad.grad", Sig::Fixed(&[I], Some(Real))),
    (GradReset, "grad.reset", Sig::Fixed(&[], None)),
    (GradCount, "grad.count", Sig::Fixed(&[], Some(Int))),
    // module "gwframe" (numeric dataframe)
    (FrameNew, "gwframe.new", Sig::Fixed(&[], Some(Int))),
    (FrameFromCsv, "gwframe.from_csv", Sig::Fixed(&[S], Some(Int))),
    (FrameRows, "gwframe.rows", Sig::Fixed(&[I], Some(Int))),
    (FrameCols, "gwframe.cols", Sig::Fixed(&[I], Some(Int))),
    (FrameColname, "gwframe.colname", Sig::Fixed(&[I, I], Some(Str))),
    (FrameGet, "gwframe.get", Sig::Fixed(&[I, I, S], Some(Real))),
    (FrameSum, "gwframe.sum", Sig::Fixed(&[I, S], Some(Real))),
    (FrameMean, "gwframe.mean", Sig::Fixed(&[I, S], Some(Real))),
    (FrameMin, "gwframe.min", Sig::Fixed(&[I, S], Some(Real))),
    (FrameMax, "gwframe.max", Sig::Fixed(&[I, S], Some(Real))),
    (FrameStd, "gwframe.std", Sig::Fixed(&[I, S], Some(Real))),
    (FrameFilter, "gwframe.filter", Sig::Fixed(&[I, S, S, R], Some(Int))),
    (FrameSort, "gwframe.sort", Sig::Fixed(&[I, S, Bool], Some(Int))),
    (FrameHead, "gwframe.head", Sig::Fixed(&[I, I], Some(Int))),
    (FrameGroupSum, "gwframe.group_sum", Sig::Fixed(&[I, S, S], Some(Int))),
    (FrameGroupMean, "gwframe.group_mean", Sig::Fixed(&[I, S, S], Some(Int))),
    (FrameToCsv, "gwframe.to_csv", Sig::Fixed(&[I, S], None)),
    (FrameShow, "gwframe.show", Sig::Fixed(&[I, I], Some(Str))),
    (FrameFree, "gwframe.free", Sig::Fixed(&[I], None)),
    // module "gwsim" (2D physics)
    (SimReset, "gwsim.reset", Sig::Fixed(&[], None)),
    (SimBody, "gwsim.body", Sig::Fixed(&[R, R, R, R], Some(Int))),
    (SimFix, "gwsim.fix", Sig::Fixed(&[I, Bool], None)),
    (SimGravity, "gwsim.gravity", Sig::Fixed(&[R, R], None)),
    (SimBounds, "gwsim.bounds", Sig::Fixed(&[R, R, R, R, R], None)),
    (SimPush, "gwsim.push", Sig::Fixed(&[I, R, R], None)),
    (SimSetVel, "gwsim.set_vel", Sig::Fixed(&[I, R, R], None)),
    (SimSetPos, "gwsim.set_pos", Sig::Fixed(&[I, R, R], None)),
    (SimStep, "gwsim.step", Sig::Fixed(&[R], None)),
    (SimX, "gwsim.x", Sig::Fixed(&[I], Some(Real))),
    (SimY, "gwsim.y", Sig::Fixed(&[I], Some(Real))),
    (SimVx, "gwsim.vx", Sig::Fixed(&[I], Some(Real))),
    (SimVy, "gwsim.vy", Sig::Fixed(&[I], Some(Real))),
    (SimCount, "gwsim.count", Sig::Fixed(&[], Some(Int))),
    (SimCollide, "gwsim.collide", Sig::Fixed(&[I, I], Some(Bool))),
    // module "synth" (audio synthesis / DSP)
    (SynthRate, "synth.rate", Sig::Fixed(&[I], None)),
    (SynthBuffer, "synth.buffer", Sig::Fixed(&[R], Some(Int))),
    (SynthTone, "synth.tone", Sig::Fixed(&[R, R, S], Some(Int))),
    (SynthSilence, "synth.silence", Sig::Fixed(&[R], Some(Int))),
    (SynthGain, "synth.gain", Sig::Fixed(&[I, R], Some(Int))),
    (SynthMix, "synth.mix", Sig::Fixed(&[I, I], Some(Int))),
    (SynthConcat, "synth.concat", Sig::Fixed(&[I, I], Some(Int))),
    (SynthFade, "synth.fade", Sig::Fixed(&[I, R, R], Some(Int))),
    (SynthLowpass, "synth.lowpass", Sig::Fixed(&[I, R], Some(Int))),
    (SynthHighpass, "synth.highpass", Sig::Fixed(&[I, R], Some(Int))),
    (SynthNormalize, "synth.normalize", Sig::Fixed(&[I], Some(Int))),
    (SynthLength, "synth.length", Sig::Fixed(&[I], Some(Int))),
    (SynthDuration, "synth.duration", Sig::Fixed(&[I], Some(Real))),
    (SynthPeak, "synth.peak", Sig::Fixed(&[I], Some(Real))),
    (SynthRms, "synth.rms", Sig::Fixed(&[I], Some(Real))),
    (SynthDominant, "synth.dominant", Sig::Fixed(&[I], Some(Real))),
    (SynthSaveWav, "synth.save_wav", Sig::Fixed(&[I, S], None)),
    (SynthLoadWav, "synth.load_wav", Sig::Fixed(&[S], Some(Int))),
    (SynthPlay, "synth.play", Sig::Fixed(&[S], None)),
    (SynthFree, "synth.free", Sig::Fixed(&[I], None)),
    // module "symbol" (symbolic mathematics)
    (SymVar, "symbol.var", Sig::Fixed(&[S], Some(Int))),
    (SymConst, "symbol.const", Sig::Fixed(&[R], Some(Int))),
    (SymAdd, "symbol.add", Sig::Fixed(&[I, I], Some(Int))),
    (SymSub, "symbol.sub", Sig::Fixed(&[I, I], Some(Int))),
    (SymMul, "symbol.mul", Sig::Fixed(&[I, I], Some(Int))),
    (SymDiv, "symbol.div", Sig::Fixed(&[I, I], Some(Int))),
    (SymPow, "symbol.pow", Sig::Fixed(&[I, I], Some(Int))),
    (SymNeg, "symbol.neg", Sig::Fixed(&[I], Some(Int))),
    (SymSin, "symbol.sin", Sig::Fixed(&[I], Some(Int))),
    (SymCos, "symbol.cos", Sig::Fixed(&[I], Some(Int))),
    (SymExp, "symbol.exp", Sig::Fixed(&[I], Some(Int))),
    (SymLn, "symbol.ln", Sig::Fixed(&[I], Some(Int))),
    (SymDiff, "symbol.diff", Sig::Fixed(&[I, I], Some(Int))),
    (SymSimplify, "symbol.simplify", Sig::Fixed(&[I], Some(Int))),
    (SymEval, "symbol.eval", Sig::Fixed(&[I, I, R], Some(Real))),
    (SymText, "symbol.text", Sig::Fixed(&[I], Some(Str))),
    (SymReset, "symbol.reset", Sig::Fixed(&[], None)),
    // module "ai" (OpenAI-compatible chat: Groq, OpenRouter, OpenAI, local Ollama)
    (AiUseGroq, "ai.use_groq", Sig::Fixed(&[S, S], None)),
    (AiUseOpenRouter, "ai.use_openrouter", Sig::Fixed(&[S, S], None)),
    (AiUseOpenAI, "ai.use_openai", Sig::Fixed(&[S, S], None)),
    (AiUseOllama, "ai.use_ollama", Sig::Fixed(&[S], None)),
    (AiEndpoint, "ai.endpoint", Sig::Fixed(&[S], None)),
    (AiKey, "ai.key", Sig::Fixed(&[S], None)),
    (AiModel, "ai.model", Sig::Fixed(&[S], None)),
    (AiSystem, "ai.system", Sig::Fixed(&[S], None)),
    (AiTemperature, "ai.temperature", Sig::Fixed(&[R], None)),
    (AiAsk, "ai.ask", Sig::Fixed(&[S], Some(Str))),
    (AiSay, "ai.say", Sig::Fixed(&[S], Some(Str))),
    (AiReset, "ai.reset", Sig::Fixed(&[], None)),
    (AiMaxTokens, "ai.max_tokens", Sig::Fixed(&[I], None)),
    (AiTopP, "ai.top_p", Sig::Fixed(&[R], None)),
    (AiSeed, "ai.seed", Sig::Fixed(&[I], None)),
    (AiStop, "ai.stop", Sig::Fixed(&[S], None)),
    (AiTimeout, "ai.timeout", Sig::Fixed(&[I], None)),
    (AiAddSystem, "ai.add_system", Sig::Fixed(&[S], None)),
    (AiAddUser, "ai.add_user", Sig::Fixed(&[S], None)),
    (AiAddAssistant, "ai.add_assistant", Sig::Fixed(&[S], None)),
    (AiHistory, "ai.history", Sig::Fixed(&[], Some(Str))),
    (AiLast, "ai.last", Sig::Fixed(&[], Some(Str))),
    (AiTokens, "ai.tokens", Sig::Fixed(&[], Some(Int))),
    (AiJson, "ai.json", Sig::Fixed(&[S], Some(Str))),
    (AiEmbed, "ai.embed", Sig::Flexible { function: true }),
    (AiModels, "ai.models", Sig::Flexible { function: true }),
    // module "task" (cooperative scheduler, intercepted by the VM)
    (TaskSpawn, "task.spawn", Sig::Flexible { function: true }),
    (TaskYield, "task.yield", Sig::Fixed(&[], None)),
    (TaskAwait, "task.await", Sig::Fixed(&[I], None)),
    (TaskDone, "task.done", Sig::Fixed(&[I], Some(Bool))),
    (TaskId, "task.id", Sig::Fixed(&[], Some(Int))),
    (TaskCount, "task.count", Sig::Fixed(&[], Some(Int))),
    (TaskChannel, "task.channel", Sig::Fixed(&[], Some(Int))),
    (TaskSend, "task.send", Sig::Fixed(&[I, S], None)),
    (TaskRecv, "task.recv", Sig::Fixed(&[I], Some(Str))),
    (TaskHas, "task.has", Sig::Fixed(&[I], Some(Bool))),
    // parallel work on every core (the VM runs it, see vm::parallel_map)
    (TaskMap, "task.map", Sig::Flexible { function: true }),
    (TaskWorkers, "task.workers", Sig::Fixed(&[I], None)),
    // ======== batch M ========
    (UnitsConvert, "units.convert", Sig::Fixed(&[R, S, S], Some(Real))),
    (UnitsKind, "units.kind", Sig::Fixed(&[S], Some(Str))),
    (UnitsList, "units.list", Sig::Flexible { function: true }),
    (ConstantsValue, "constants.value", Sig::Fixed(&[S], Some(Real))),
    (ConstantsList, "constants.list", Sig::Flexible { function: true }),
];

/// Built-in modules provided by the interpreter (imported with `import <name>`).
pub const BUILTIN_MODULES: &[&str] = &[
    "text", "hash", "web", "data", "clock", "encode", "shell", "ui", "ffi", "pylib", "math", "bits",
    "numbers", "geom", "str", "geo", "color", "valid", "pick", "env", "path", "os", "dir", "file",
    "tmp", "args", "csv", "stats", "finance", "music", "vec", "unicode", "health", "elec",
    "physics", "weather", "nungw", "counter", "chart", "table", "iter", "chem", "ease", "gwgame",
    "model", "db", "serve", "proc", "gtq", "net", "grad", "gwframe", "gwsim", "synth", "symbol",
    "ai", "task", "units", "constants",
    // no functions of its own: `import jit` turns on the compiler
    "jit",
];

/// Functions that moved when the standard library was put in order (0.1.8): the old
/// name and the new one, or "" when the function was removed.
pub const MOVED_FUNCTIONS: &[(&str, &str)] = &[
    ("a1z26.decode", "encode.from_a1z26"),
    ("a1z26.encode", "encode.a1z26"),
    ("abbreviate.number", "numbers.abbreviate"),
    ("acceleration.g_to_mps2", "units.convert(x, \"standardgravity\", \"m/s2\")"),
    ("acceleration.mps2_to_g", "units.convert(x, \"m/s2\", \"standardgravity\")"),
    ("acronym.of", "str.acronym"),
    ("adler.value", "hash.adler32"),
    ("age.years", "clock.age"),
    ("ahyper.acosh", "math.acosh"),
    ("ahyper.asinh", "math.asinh"),
    ("ahyper.atanh", "math.atanh"),
    ("align.down", "bits.align_down"),
    ("align.up", "bits.align_up"),
    ("aliquot.is_abundant", "numbers.is_abundant"),
    ("aliquot.is_deficient", "numbers.is_deficient"),
    ("aliquot.is_perfect", "numbers.is_perfect"),
    ("amicable.are", "numbers.amicable"),
    ("anagram.of", "str.is_anagram"),
    ("angle.normalize", "math.normalize_angle"),
    ("angle.to_degrees", "math.degrees"),
    ("angle.to_radians", "math.radians"),
    ("annuity.present_value", "finance.annuity"),
    ("annulus.area", "geom.annulus_area"),
    ("approx.equal", "math.approx_equal"),
    ("apr.to_annual", "finance.annual_rate"),
    ("apr.to_monthly", "finance.monthly_rate"),
    ("area.acre_to_hectare", "units.convert(x, \"acre\", \"hectare\")"),
    ("area.acre_to_sqm", "units.convert(x, \"acre\", \"squaremetre\")"),
    ("area.hectare_to_acre", "units.convert(x, \"hectare\", \"acre\")"),
    ("area.sqft_to_sqm", "units.convert(x, \"squarefoot\", \"squaremetre\")"),
    ("area.sqm_to_acre", "units.convert(x, \"squaremetre\", \"acre\")"),
    ("area.sqm_to_sqft", "units.convert(x, \"squaremetre\", \"squarefoot\")"),
    ("area2.acres_to_hectares", "units.convert(x, \"acre\", \"hectare\")"),
    ("area2.hectares_to_acres", "units.convert(x, \"hectare\", \"acre\")"),
    ("area2.sqkm_to_sqmi", "units.convert(x, \"squarekilometre\", \"squaremile\")"),
    ("area2.sqmi_to_sqkm", "units.convert(x, \"squaremile\", \"squarekilometre\")"),
    ("arithseries.sum", "numbers.arithmetic_sum"),
    ("armstrong.is", "numbers.is_armstrong"),
    ("ascii.is_alpha", "str.is_alpha"),
    ("ascii.is_digit", "str.is_digit"),
    ("ascii.is_lower", "str.is_lower"),
    ("ascii.is_space", "str.is_space"),
    ("ascii.is_upper", "str.is_upper"),
    ("aspect.ratio", "geom.aspect_ratio"),
    ("astro.au_to_km", "units.convert(x, \"astronomicalunit\", \"kilometre\")"),
    ("astro.km_to_au", "units.convert(x, \"kilometre\", \"astronomicalunit\")"),
    ("astro.km_to_ly", "units.convert(x, \"kilometre\", \"lightyear\")"),
    ("astro.ly_to_km", "units.convert(x, \"lightyear\", \"kilometre\")"),
    ("atbash.apply", "encode.atbash"),
    ("autonomy.distance", "elec.range"),
    ("avgword.average", "str.average_word"),
    ("bankers.round", "math.round_bankers"),
    ("base.from", "numbers.from_base"),
    ("base.to", "numbers.to_base"),
    ("base32.decode", "encode.from_base32"),
    ("base32.encode", "encode.base32"),
    ("battery.runtime", "elec.battery_runtime"),
    ("bearing.between", "geo.bearing"),
    ("beaufort.from_kmh", "weather.beaufort"),
    ("bin.decode", "encode.from_binary"),
    ("bin.encode", "encode.binary"),
    ("bmi.category", "health.bmi_category"),
    ("bmi.value", "health.bmi"),
    ("bmr.men", "health.bmr_men"),
    ("bmr.women", "health.bmr_women"),
    ("breakeven.units", "finance.breakeven"),
    ("buoyancy.force", "physics.buoyancy"),
    ("byteops.high", "bits.high_byte"),
    ("byteops.low", "bits.low_byte"),
    ("caesar.decode", "encode.from_caesar"),
    ("caesar.encode", "encode.caesar"),
    ("capacitors.parallel2", "elec.capacitors_parallel"),
    ("capacitors.series2", "elec.capacitors_series"),
    ("caps.first", "str.capitalize"),
    ("cardtype.of", "valid.card_type"),
    ("case.camel", "str.camel"),
    ("case.kebab", "str.kebab"),
    ("case.snake", "str.snake"),
    ("case.title", "str.title"),
    ("cents.from_cents", "finance.from_cents"),
    ("cents.to_cents", "finance.to_cents"),
    ("cerp.of", "math.cerp"),
    ("choose.combinations", "numbers.combinations"),
    ("choose.permutations", "numbers.permutations"),
    ("circle.area", "geom.circle_area"),
    ("circle.circumference", "geom.circle_circumference"),
    ("circle.diameter", "geom.circle_diameter"),
    ("clamp01.of", "math.clamp01"),
    ("clampf.between", "math.clamp"),
    ("clampint.between", "math.clamp_int"),
    ("clap.text", ""),
    ("coin.flip", "pick.coin"),
    ("collatz.steps", "numbers.collatz_steps"),
    ("collatzmax.peak", "numbers.collatz_peak"),
    ("commission.of", "finance.commission"),
    ("compare.of", "math.compare"),
    ("compass.direction", "geo.compass"),
    ("complex.abs", "math.complex_abs"),
    ("complex.arg", "math.complex_arg"),
    ("cone.surface", "geom.cone_surface"),
    ("cone.volume", "geom.cone_volume"),
    ("consonants.count", "str.count_consonants"),
    ("contrast.ratio", "color.contrast"),
    ("cooking.ml_to_tbsp", "units.convert(x, \"millilitre\", \"tablespoon\")"),
    ("cooking.ml_to_tsp", "units.convert(x, \"millilitre\", \"teaspoon\")"),
    ("cooking.tbsp_to_ml", "units.convert(x, \"tablespoon\", \"millilitre\")"),
    ("cooking.tsp_to_ml", "units.convert(x, \"teaspoon\", \"millilitre\")"),
    ("coprime.are", "numbers.coprime"),
    ("count.chars", "str.count_chars"),
    ("count.lines", "str.count_lines"),
    ("count.vowels", "str.count_vowels"),
    ("count.words", "str.count_words"),
    ("crc.value", "hash.crc32"),
    ("cuboid.surface", "geom.cuboid_surface"),
    ("cuboid.volume", "geom.cuboid_volume"),
    ("curve.grade", "stats.curve"),
    ("cycle.index", "math.cycle_index"),
    ("cylinder.surface", "geom.cylinder_surface"),
    ("cylinder.volume", "geom.cylinder_volume"),
    ("datarate.mbps_to_mbs", "units.convert(x, \"mbps\", \"mb/s\")"),
    ("datarate.mbs_to_mbps", "units.convert(x, \"mb/s\", \"mbps\")"),
    ("date2.day_of_year", "clock.day_of_year"),
    ("date2.days_in_year", "clock.days_in_year"),
    ("date2.weekday_num", "clock.weekday_number"),
    ("db.db_to_gain", "music.db_to_gain"),
    ("db.gain_to_db", "music.gain_to_db"),
    ("decay.amount", "physics.decay"),
    ("dedup.chars", "str.dedup"),
    ("density.gcm3_to_kgm3", "units.convert(x, \"g/cm3\", \"kg/m3\")"),
    ("density.kgm3_to_gcm3", "units.convert(x, \"kg/m3\", \"g/cm3\")"),
    ("depreciation.straight_line", "finance.depreciation"),
    ("dewpoint.of", "weather.dew_point"),
    ("dice.many", "pick.dice_many"),
    ("dice.roll", "pick.dice"),
    ("digitroot.of", "numbers.digital_root"),
    ("digits.count", "numbers.digit_count"),
    ("digits.reverse", "numbers.reverse_digits"),
    ("digits.sum", "numbers.digit_sum"),
    ("digitsonly.of", "str.digits_only"),
    ("discount.apply", "finance.discount"),
    ("discount.saved", "finance.discount_saved"),
    ("disemvowel.of", "str.remove_vowels"),
    ("divisible.by", "numbers.divisible"),
    ("djb2.hash", "hash.djb2"),
    ("doppler.observed", "physics.doppler"),
    ("dosage.by_weight", "health.dosage"),
    ("dotcase.of", "str.dot_case"),
    ("duration.human", "clock.human"),
    ("ean.check_digit", "valid.ean_check_digit"),
    ("efficiency.percent", "physics.efficiency"),
    ("elapsed.percent", "clock.elapsed_percent"),
    ("ellipse.area", "geom.ellipse_area"),
    ("ellipse.perimeter", "geom.ellipse_perimeter"),
    ("ellipsoid.volume", "geom.ellipsoid_volume"),
    ("emissions.from_km", "weather.emissions"),
    ("endian.swap16", "bits.swap16"),
    ("endian.swap32", "bits.swap32"),
    ("energy.calorie_to_joule", "units.convert(x, \"calorie\", \"joule\")"),
    ("energy.joule_to_calorie", "units.convert(x, \"joule\", \"calorie\")"),
    ("energy.joule_to_kwh", "units.convert(x, \"joule\", \"kilowatthour\")"),
    ("energy.kwh_to_joule", "units.convert(x, \"kilowatthour\", \"joule\")"),
    ("erf.of", "math.erf"),
    ("escape.velocity", "physics.escape_velocity"),
    ("expandtabs.of", "str.expand_tabs"),
    ("factor.count", "numbers.divisor_count"),
    ("factor.sum", "numbers.divisor_sum"),
    ("fib.at", "numbers.fibonacci"),
    ("finance2.cagr", "finance.cagr"),
    ("finance2.current_ratio", "finance.current_ratio"),
    ("finance2.debt_ratio", "finance.debt_ratio"),
    ("finance2.effective_rate", "finance.effective_rate"),
    ("finance2.eps", "finance.eps"),
    ("finance2.fv", "finance.fv"),
    ("finance2.pe_ratio", "finance.pe_ratio"),
    ("finance2.pv", "finance.pv"),
    ("finance2.real_return", "finance.real_return"),
    ("finance2.roe", "finance.roe"),
    ("fizzbuzz.at", ""),
    ("flow.lpm_to_m3h", "units.convert(x, \"litreperminute\", \"cubicmetreperhour\")"),
    ("flow.m3h_to_lpm", "units.convert(x, \"cubicmetreperhour\", \"litreperminute\")"),
    ("fnv.hash", "hash.fnv"),
    ("force.lbf_to_newton", "units.convert(x, \"poundforce\", \"newton\")"),
    ("force.newton_to_lbf", "units.convert(x, \"newton\", \"poundforce\")"),
    ("frac.part", "math.fraction_part"),
    ("frac.whole", "math.whole_part"),
    ("fraction.simplify", "numbers.simplify_fraction"),
    ("fraction.to_decimal", "numbers.fraction_to_decimal"),
    ("freefall.distance", "physics.fall_distance"),
    ("freefall.velocity", "physics.fall_velocity"),
    ("frequency.hz_to_rpm", "units.convert(x, \"hertz\", \"rpm\")"),
    ("frequency.rpm_to_hz", "units.convert(x, \"rpm\", \"hertz\")"),
    ("frustum.volume", "geom.frustum_volume"),
    ("fuel.l100km_to_mpg", "units.convert(x, \"l/100km\", \"mpg\")"),
    ("fuel.mpg_to_l100km", "units.convert(x, \"mpg\", \"l/100km\")"),
    ("gammaf.of", "math.gamma"),
    ("gauss.pdf", "math.gauss"),
    ("gear.ratio", "physics.gear_ratio"),
    ("geoseries.sum", "numbers.geometric_sum"),
    ("gforce.turn", "physics.g_force"),
    ("glucose.mgdl_to_mmol", "health.glucose_mmol"),
    ("glucose.mmol_to_mgdl", "health.glucose_mgdl"),
    ("gpa.from_percent", "stats.gpa"),
    ("grad.deg_to_grad", "units.convert(x, \"degree\", \"gradian\")"),
    ("grad.grad_to_deg", "units.convert(x, \"gradian\", \"degree\")"),
    ("grad.grad_to_rad", "units.convert(x, \"gradian\", \"radian\")"),
    ("grad.rad_to_grad", "units.convert(x, \"radian\", \"gradian\")"),
    ("grade.letter", "stats.letter_grade"),
    ("gravity.on", "physics.gravity_on"),
    ("graycode.decode", "bits.from_gray"),
    ("graycode.encode", "bits.gray"),
    ("growth.amount", "finance.growth"),
    ("halflife.remaining", "physics.half_life"),
    ("hamming.distance", "str.hamming"),
    ("happy.is", "numbers.is_happy"),
    ("harmonic.number", "numbers.harmonic"),
    ("health2.bsa", "health.bsa"),
    ("health2.calories_running", "health.calories_running"),
    ("health2.calories_walking", "health.calories_walking"),
    ("health2.target_hr", "health.target_hr"),
    ("health2.vo2max", "health.vo2max"),
    ("health2.waist_hip", "health.waist_hip"),
    ("heartrate.max", "health.max_heart_rate"),
    ("heartrate.zone", "health.heart_zone"),
    ("heat.index", "weather.heat_index"),
    ("hex.decode", "encode.from_hex"),
    ("hex.encode", "encode.hex"),
    ("hexagon.area", "geom.hexagon_area"),
    ("hexagonal.number", "numbers.hexagonal"),
    ("hexcolor.valid", "valid.hex_color"),
    ("html.escape", "encode.html"),
    ("html.unescape", "encode.from_html"),
    ("humidex.of", "weather.humidex"),
    ("hyper.cosh", "math.cosh"),
    ("hyper.sinh", "math.sinh"),
    ("hyper.tanh", "math.tanh"),
    ("hypot3.of", "math.hypot3"),
    ("idealweight.for_height", "health.ideal_weight"),
    ("impulse.of", "physics.impulse"),
    ("incline.degrees_to_percent", "geom.incline_percent"),
    ("incline.percent_to_degrees", "geom.incline_degrees"),
    ("indent.by", "str.indent"),
    ("inflation.adjust", "finance.inflation_adjust"),
    ("initials.of", "str.initials"),
    ("interest.compound", "finance.compound_interest"),
    ("interest.simple", "finance.simple_interest"),
    ("ipv4.valid", "valid.ipv4"),
    ("isbn.valid", "valid.isbn"),
    ("ispow2.of", "bits.is_pow2"),
    ("isqrt.of", "math.isqrt"),
    ("kinematics.distance", "physics.kinematic_distance"),
    ("kinematics.final_velocity", "physics.final_velocity"),
    ("kitchen.cup_to_floz", "units.convert(x, \"cup\", \"fluidounce\")"),
    ("kitchen.floz_to_ml", "units.convert(x, \"fluidounce\", \"millilitre\")"),
    ("kitchen.grams_to_oz", "units.convert(x, \"gram\", \"ounce\")"),
    ("kitchen.lb_to_oz", "units.convert(x, \"pound\", \"ounce\")"),
    ("kitchen.ml_to_floz", "units.convert(x, \"millilitre\", \"fluidounce\")"),
    ("kitchen.oz_to_grams", "units.convert(x, \"ounce\", \"gram\")"),
    ("kitchen.tbsp_to_cup", "units.convert(x, \"tablespoon\", \"cup\")"),
    ("kitchen.tsp_to_tbsp", "units.convert(x, \"teaspoon\", \"tablespoon\")"),
    ("leap.year", "clock.is_leap"),
    ("led.resistor", "elec.led_resistor"),
    ("leet.encode", ""),
    ("length.feet_to_meters", "units.convert(x, \"foot\", \"metre\")"),
    ("length.km_to_miles", "units.convert(x, \"kilometre\", \"mile\")"),
    ("length.meters_to_feet", "units.convert(x, \"metre\", \"foot\")"),
    ("length.miles_to_km", "units.convert(x, \"mile\", \"kilometre\")"),
    ("lens.diopter", "physics.lens_diopter"),
    ("lens.focal", "physics.lens_focal"),
    ("lerp.between", "math.lerp"),
    ("lerp.map_range", "math.map_range"),
    ("lettersonly.of", "str.letters_only"),
    ("levenshtein.distance", "str.levenshtein"),
    ("light.distance_in_lightyears", "units.convert(x, \"km\", \"lightyear\")"),
    ("light.speed", "constants.value(\"speed_of_light\") / 1000"),
    ("light.time_to_travel", "physics.light_time"),
    ("light.years_to_km", "units.convert(x, \"lightyear\", \"km\")"),
    ("loan.payment", "finance.loan_payment"),
    ("logic.implies", "bits.implies"),
    ("logic.nand", "bits.nand"),
    ("logic.nor", "bits.nor"),
    ("logic.xor", "bits.bool_xor"),
    ("logs.natural", "math.ln"),
    ("logs.ten", "math.log10"),
    ("logs.two", "math.log2"),
    ("lorem.words", "pick.lorem"),
    ("lorentz.factor", "physics.lorentz"),
    ("lucas.number", "numbers.lucas"),
    ("luhn.valid", "valid.luhn"),
    ("luminance.of", "color.luminance"),
    ("lux.fc_to_lux", "units.convert(x, \"footcandle\", \"lux\")"),
    ("lux.lux_to_fc", "units.convert(x, \"lux\", \"footcandle\")"),
    ("mac.valid", "valid.mac"),
    ("map.mercator_y", "geo.mercator_y"),
    ("map.tile_x", "geo.tile_x"),
    ("map.tile_y", "geo.tile_y"),
    ("markup.margin", "finance.markup_margin"),
    ("markup.price", "finance.markup_price"),
    ("mask.all", "str.mask"),
    ("mask.middle", "str.mask_middle"),
    ("means.geometric2", "stats.geometric_mean2"),
    ("means.harmonic2", "stats.harmonic_mean2"),
    ("means.of2", "stats.mean2"),
    ("midpoint.of", "vec.midpoint"),
    ("minmaxnorm.of", "stats.normalize"),
    ("modular.pow", "math.mod_pow"),
    ("modulo.floordiv", "math.floor_div"),
    ("modulo.wrap", "math.wrap_int"),
    ("moment.of", "physics.moment"),
    ("money.format", "finance.format"),
    ("month.days", "clock.month_days"),
    ("month.name", "clock.month_name"),
    ("morse.decode", "encode.from_morse"),
    ("morse.encode", "encode.morse"),
    ("motion.distance", "physics.travel_distance"),
    ("motion.speed", "physics.speed"),
    ("motion.time", "physics.travel_time"),
    ("multi.gcd3", "math.gcd3"),
    ("multi.lcm3", "math.lcm3"),
    ("nanoid.make", "pick.nanoid"),
    ("nato.encode", "encode.nato"),
    ("nautical.km_to_nmi", "units.convert(x, \"kilometre\", \"nauticalmile\")"),
    ("nautical.nmi_to_km", "units.convert(x, \"nauticalmile\", \"kilometre\")"),
    ("nextpow2.of", "bits.next_pow2"),
    ("ngon.apothem", "geom.ngon_apothem"),
    ("ngon.perimeter", "geom.ngon_perimeter"),
    ("nibble.high", "bits.high_nibble"),
    ("nibble.low", "bits.low_nibble"),
    ("normalize.spaces", "str.normalize_spaces"),
    ("nospaces.of", "str.remove_spaces"),
    ("note.cents", "music.cents"),
    ("note.frequency", "music.note_frequency"),
    ("octahedron.volume", "geom.octahedron_volume"),
    ("odds.from_prob", "stats.prob_to_odds"),
    ("odds.to_prob", "stats.odds_to_prob"),
    ("ohm.current", "elec.current"),
    ("ohm.power", "elec.power"),
    ("ohm.resistance", "elec.resistance"),
    ("ohm.voltage", "elec.voltage"),
    ("optics.focal_from_radius", "physics.focal_from_radius"),
    ("optics.magnification", "physics.magnification"),
    ("optics.power", "physics.optical_power"),
    ("optics.snell", "physics.snell"),
    ("orbit.period", "physics.orbit_period"),
    ("ordinal.of", "numbers.ordinal"),
    ("otp.code", "pick.otp"),
    ("oven.c_to_gasmark", ""),
    ("oven.gasmark_to_c", ""),
    ("pace.kmh_to_minkm", "units.convert(x, \"kmh\", \"min/km\")"),
    ("pace.minkm_to_kmh", "units.convert(x, \"min/km\", \"kmh\")"),
    ("padovan.number", "numbers.padovan"),
    ("palindrome.number", "numbers.is_palindrome"),
    ("palindrome.text", "str.is_palindrome"),
    ("parallelogram.area", "geom.parallelogram_area"),
    ("parity.is_even", "numbers.is_even"),
    ("parity.is_odd", "numbers.is_odd"),
    ("password.make", "pick.password"),
    ("pathcase.of", "str.path_case"),
    ("pendulum.period", "physics.pendulum_period"),
    ("pentagon.area", "geom.pentagon_area"),
    ("pentagonal.number", "numbers.pentagonal"),
    ("percent.change", "math.percent_change"),
    ("percent.of", "math.percent_of"),
    ("perfect.is", "numbers.is_perfect"),
    ("ph.concentration", "chem.concentration_from_ph"),
    ("ph.from_concentration", "chem.ph"),
    ("physics2.coulomb", "physics.coulomb"),
    ("physics2.de_broglie", "physics.de_broglie"),
    ("physics2.energy_mass", "physics.energy_mass"),
    ("physics2.photon_energy", "physics.photon_energy"),
    ("pig.latin", ""),
    ("plural.of", "str.plural"),
    ("point.distance", "vec.distance"),
    ("point.manhattan", "vec.manhattan"),
    ("point3.distance", "vec.distance3"),
    ("polar.to_angle", "vec.polar_to_angle"),
    ("polar.to_r", "vec.polar_to_r"),
    ("polar.to_x", "vec.polar_to_x"),
    ("polar.to_y", "vec.polar_to_y"),
    ("polygon.area", "geom.polygon_area"),
    ("polygon.interior_angle", "geom.polygon_angle"),
    ("polygonal.number", "numbers.polygonal"),
    ("pow.cube", "math.cube"),
    ("pow.of", "power(x, y)"),
    ("pow.square", "math.square"),
    ("power.hp_to_watt", "units.convert(x, \"horsepower\", \"watt\")"),
    ("power.watt_to_hp", "units.convert(x, \"watt\", \"horsepower\")"),
    ("precise.expm1", "math.expm1"),
    ("precise.log1p", "math.log1p"),
    ("pressure.atm_to_bar", "units.convert(x, \"atmosphere\", \"bar\")"),
    ("pressure.bar_to_atm", "units.convert(x, \"bar\", \"atmosphere\")"),
    ("pressure.bar_to_pascal", "units.convert(x, \"bar\", \"pascal\")"),
    ("pressure.bar_to_psi", "units.convert(x, \"bar\", \"psi\")"),
    ("pressure.pascal_to_bar", "units.convert(x, \"pascal\", \"bar\")"),
    ("pressure.psi_to_bar", "units.convert(x, \"psi\", \"bar\")"),
    ("prevprime.before", "numbers.prev_prime"),
    ("prime.next", "numbers.next_prime"),
    ("prime.nth", "numbers.nth_prime"),
    ("primecount.below", "numbers.prime_count"),
    ("primorial.of", "numbers.primorial"),
    ("prism.volume", "geom.prism_volume"),
    ("prob.and", "stats.prob_and"),
    ("prob.invert", "stats.prob_not"),
    ("prob.or", "stats.prob_or"),
    ("prob2.binomial_pmf", "stats.binomial_pmf"),
    ("prob2.normal_cdf", "stats.normal_cdf"),
    ("prob2.normal_pdf", "stats.normal_pdf"),
    ("prob2.poisson_pmf", "stats.poisson_pmf"),
    ("profit.amount", "finance.profit"),
    ("profit.margin", "finance.profit_margin"),
    ("projectile.flight_time", "physics.projectile_flight_time"),
    ("projectile.max_height", "physics.projectile_max_height"),
    ("projectile.range", "physics.projectile_range"),
    ("pronic.number", "numbers.pronic"),
    ("proportion.solve", "math.proportion"),
    ("pyramid.volume", "geom.pyramid_volume"),
    ("quadratic.discriminant", "math.discriminant"),
    ("quadratic.root1", "math.quadratic_root1"),
    ("quadratic.root2", "math.quadratic_root2"),
    ("quake.energy", "physics.quake_energy"),
    ("quote.add", "str.quote"),
    ("radiation.gray_to_rad", "units.convert(x, \"gray\", \"rad_dose\")"),
    ("radiation.rad_to_gray", "units.convert(x, \"rad_dose\", \"gray\")"),
    ("radiation.rem_to_sievert", "units.convert(x, \"rem\", \"sievert\")"),
    ("radiation.sievert_to_rem", "units.convert(x, \"sievert\", \"rem\")"),
    ("randcolor.hex", "color.random"),
    ("range.contains", "math.in_range"),
    ("readtime.minutes", "str.reading_minutes"),
    ("reciprocal.of", "math.reciprocal"),
    ("rectangle.area", "geom.rect_area"),
    ("rectangle.diagonal", "geom.rect_diagonal"),
    ("rectangle.perimeter", "geom.rect_perimeter"),
    ("redshift.z", "physics.redshift"),
    ("relu.of", "math.relu"),
    ("resistors.parallel2", "elec.resistors_parallel"),
    ("resistors.series2", "elec.resistors_series"),
    ("revbits.of", "bits.reverse"),
    ("rhombus.area", "geom.rhombus_area"),
    ("rle.decode", "encode.from_rle"),
    ("rle.encode", "encode.rle"),
    ("roi.percent", "finance.roi"),
    ("roman.from", "numbers.from_roman"),
    ("roman.to", "numbers.to_roman"),
    ("root.cube", "math.cbrt"),
    ("root.nth", "math.nth_root"),
    ("root.square", "math.square_root"),
    ("rot13.apply", "encode.rot13"),
    ("rot47.apply", "encode.rot47"),
    ("rot5.digits", "encode.rot5"),
    ("rotstr.left", "str.rotate_left"),
    ("rotstr.right", "str.rotate_right"),
    ("rounding.down", "math.round_down"),
    ("rounding.half_up", "math.round_half_up"),
    ("rounding.to_multiple", "math.round_to_multiple"),
    ("rounding.up", "math.round_up"),
    ("rpg.crit", "gwgame.crit"),
    ("rpg.damage", "gwgame.damage"),
    ("rpg.hit_chance", "gwgame.hit_chance"),
    ("rpg.level_from_xp", "gwgame.level_from_xp"),
    ("rpg.xp_for_level", "gwgame.xp_for_level"),
    ("rule72.years", "finance.rule72"),
    ("savings.future_value", "finance.savings"),
    ("scientific.notation", "numbers.scientific"),
    ("screaming.of", "str.constant_case"),
    ("screen.ppi", "geom.ppi"),
    ("sdbm.hash", "hash.sdbm"),
    ("season.of", "clock.season"),
    ("sector.arc", "geom.sector_arc"),
    ("sector.area", "geom.sector_area"),
    ("sentencecase.of", "str.sentence_case"),
    ("seq.catalan", "numbers.catalan"),
    ("seq.cube", "numbers.cube_number"),
    ("seq.square", "numbers.square_number"),
    ("seq.tetrahedral", "numbers.tetrahedral"),
    ("seq.triangular", "numbers.triangular"),
    ("shout.it", ""),
    ("shout.whisper", ""),
    ("sigmoid.of", "math.sigmoid"),
    ("sinc.of", "math.sinc"),
    ("size.human", "str.human_size"),
    ("slope.between", "geom.slope"),
    ("slug.make", "str.slug"),
    ("smoothstep.of", "math.smoothstep"),
    ("softsign.of", "math.softsign"),
    ("solarpower.watts", "elec.solar_watts"),
    ("sound.add", "music.add_decibels"),
    ("sound2.distance_from_delay", "physics.sound_distance"),
    ("sound2.speed", "constants.value(\"speed_of_sound\")"),
    ("sound2.time_for_distance", "physics.sound_time"),
    ("soundex.of", "str.soundex"),
    ("space.gravity_force", "physics.gravity_force"),
    ("space.orbital_velocity", "physics.orbital_velocity"),
    ("space.schwarzschild", "physics.schwarzschild"),
    ("space.surface_gravity", "physics.surface_gravity"),
    ("special.gudermannian", "math.gudermannian"),
    ("special.logit", "math.logit"),
    ("special.softplus", "math.softplus"),
    ("special.stirling", "math.stirling"),
    ("specificgravity.of", "physics.specific_gravity"),
    ("speed.kmh_to_knot", "units.convert(x, \"kmh\", \"knot\")"),
    ("speed.kmh_to_mph", "units.convert(x, \"kmh\", \"mph\")"),
    ("speed.kmh_to_mps", "units.convert(x, \"kmh\", \"m/s\")"),
    ("speed.knot_to_kmh", "units.convert(x, \"knot\", \"kmh\")"),
    ("speed.mph_to_kmh", "units.convert(x, \"mph\", \"kmh\")"),
    ("speed.mps_to_kmh", "units.convert(x, \"m/s\", \"kmh\")"),
    ("sphere.surface", "geom.sphere_surface"),
    ("sphere.volume", "geom.sphere_volume"),
    ("splitbill.per_person", "finance.split_bill"),
    ("spongebob.mock", ""),
    ("spring.force", "physics.spring_force"),
    ("spring.period", "physics.spring_period"),
    ("star.number", "numbers.star"),
    ("stats2.coefficient_variation", "stats.coefficient_variation"),
    ("stats2.margin_error", "stats.margin_error"),
    ("stats2.standard_error", "stats.standard_error"),
    ("step.at", "math.step"),
    ("stone.kg_to_stone", "units.convert(x, \"kilogram\", \"stone\")"),
    ("stone.stone_to_kg", "units.convert(x, \"stone\", \"kilogram\")"),
    ("storage.bits_to_bytes", "units.convert(x, \"bit\", \"byte\")"),
    ("storage.bytes_to_kb", "units.convert(x, \"byte\", \"kibibyte\")"),
    ("storage.gb_to_tb", "units.convert(x, \"gibibyte\", \"tebibyte\")"),
    ("storage.kb_to_mb", "units.convert(x, \"kibibyte\", \"mebibyte\")"),
    ("storage.mb_to_gb", "units.convert(x, \"mebibyte\", \"gibibyte\")"),
    ("storage.tb_to_pb", "units.convert(x, \"tebibyte\", \"pebibyte\")"),
    ("strip.prefix", "str.strip_prefix"),
    ("strip.suffix", "str.strip_suffix"),
    ("swapcase.apply", "str.swap_case"),
    ("syllables.count", "str.syllables"),
    ("tax.add", "finance.add_tax"),
    ("tax.remove", "finance.remove_tax"),
    ("tdee.from_bmr", "health.tdee"),
    ("temp.c_to_f", "units.convert(x, \"celsius\", \"fahrenheit\")"),
    ("temp.c_to_k", "units.convert(x, \"celsius\", \"kelvin\")"),
    ("temp.f_to_c", "units.convert(x, \"fahrenheit\", \"celsius\")"),
    ("temp.k_to_c", "units.convert(x, \"kelvin\", \"celsius\")"),
    ("temp2.c_to_rankine", "units.convert(x, \"celsius\", \"rankine\")"),
    ("temp2.c_to_reaumur", "units.convert(x, \"celsius\", \"reaumur\")"),
    ("temp2.f_to_rankine", "units.convert(x, \"fahrenheit\", \"rankine\")"),
    ("temp2.rankine_to_c", "units.convert(x, \"rankine\", \"celsius\")"),
    ("temp2.rankine_to_f", "units.convert(x, \"rankine\", \"fahrenheit\")"),
    ("temp2.reaumur_to_c", "units.convert(x, \"reaumur\", \"celsius\")"),
    ("tempo.bpm_to_ms", "music.bpm_to_ms"),
    ("tempo.ms_to_bpm", "music.ms_to_bpm"),
    ("tetrahedron.surface", "geom.tetrahedron_surface"),
    ("tetrahedron.volume", "geom.tetrahedron_volume"),
    ("thermo.energy", "physics.heat_energy"),
    ("timeof.days_to_seconds", "units.convert(x, \"day\", \"second\")"),
    ("timeof.hours_to_seconds", "units.convert(x, \"hour\", \"second\")"),
    ("timeof.seconds_to_days", "units.convert(x, \"second\", \"day\")"),
    ("timeof.seconds_to_hours", "units.convert(x, \"second\", \"hour\")"),
    ("tip.amount", "finance.tip"),
    ("tip.total", "finance.tip_total"),
    ("token.hex", "pick.token"),
    ("torque.lbft_to_nm", "units.convert(x, \"poundforcefoot\", \"newtonmetre\")"),
    ("torque.nm_to_lbft", "units.convert(x, \"newtonmetre\", \"poundforcefoot\")"),
    ("torus.volume", "geom.torus_volume"),
    ("totient.of", "numbers.totient"),
    ("transform.rotate_x", "vec.rotate_x"),
    ("transform.rotate_y", "vec.rotate_y"),
    ("trapezoid.area", "geom.trapezoid_area"),
    ("triangle.heron", "geom.triangle_heron"),
    ("triangle.hypotenuse", "geom.hypotenuse"),
    ("triangle.is_right", "geom.is_right_triangle"),
    ("tribonacci.number", "numbers.tribonacci"),
    ("trig2.chord", "math.chord"),
    ("trig2.coversin", "math.coversin"),
    ("trig2.excosec", "math.excosec"),
    ("trig2.exsec", "math.exsec"),
    ("trig2.haversin", "math.haversin"),
    ("trig2.versin", "math.versin"),
    ("trigx.cot", "math.cot"),
    ("trigx.csc", "math.csc"),
    ("trigx.sec", "math.sec"),
    ("truncate.to", "str.truncate"),
    ("truncate.words", "str.truncate_words"),
    ("turn.from_deg", "units.convert(x, \"degree\", \"turn\")"),
    ("turn.from_rad", "units.convert(x, \"radian\", \"turn\")"),
    ("turn.to_deg", "units.convert(x, \"turn\", \"degree\")"),
    ("turn.to_rad", "units.convert(x, \"turn\", \"radian\")"),
    ("typography.inch_to_pt", "units.convert(x, \"inch\", \"point\")"),
    ("typography.mm_to_pt", "units.convert(x, \"millimetre\", \"point\")"),
    ("typography.pt_to_inch", "units.convert(x, \"point\", \"inch\")"),
    ("typography.pt_to_mm", "units.convert(x, \"point\", \"millimetre\")"),
    ("url.decode", "encode.from_url"),
    ("url.encode", "encode.url"),
    ("uuid.make", "pick.uuid"),
    ("vec2.angle", "vec.angle"),
    ("vec2.dot", "vec.dot"),
    ("vec2.length", "vec.length"),
    ("vec3.dot", "vec.dot3"),
    ("vec3.length", "vec.length3"),
    ("vigenere.decode", "encode.from_vigenere"),
    ("vigenere.encode", "encode.vigenere"),
    ("volume.cup_to_ml", "units.convert(x, \"cup_us\", \"millilitre\")"),
    ("volume.gallon_to_liter", "units.convert(x, \"gallon_us\", \"litre\")"),
    ("volume.liter_to_gallon", "units.convert(x, \"litre\", \"gallon_us\")"),
    ("volume.liter_to_ml", "units.convert(x, \"litre\", \"millilitre\")"),
    ("volume.ml_to_cup", "units.convert(x, \"millilitre\", \"cup_us\")"),
    ("volume.ml_to_liter", "units.convert(x, \"millilitre\", \"litre\")"),
    ("wage.overtime", "finance.overtime_wage"),
    ("wage.weekly", "finance.weekly_wage"),
    ("water.daily", "health.daily_water"),
    ("wave.frequency", "physics.wave_frequency"),
    ("wave.period", "physics.wave_period"),
    ("wave.wavelength", "physics.wavelength"),
    ("wave2.angular", "physics.angular_frequency"),
    ("wave2.frequency", "physics.frequency"),
    ("wave2.period", "physics.period"),
    ("weburl.valid", "valid.url"),
    ("weekday.of", "clock.weekday"),
    ("weight.kg_to_lb", "units.convert(x, \"kilogram\", \"pound\")"),
    ("weight.lb_to_kg", "units.convert(x, \"pound\", \"kilogram\")"),
    ("wind.chill", "weather.wind_chill"),
    ("words.first", "str.first_word"),
    ("words.last", "str.last_word"),
    ("words.reverse", "str.reverse_words"),
    ("work.joules", "physics.work"),
    ("wrap.at", "str.wrap"),
    ("wrapv.into", "math.wrap"),
    ("yesno.of", "str.yes_no"),
    ("zfill.of", "str.zfill"),
    ("zodiac.sign", ""),
    ("zscore.of", "stats.zscore"),
];

/// Modules that are no longer in the standard library, with what to write instead
/// ("" when they were removed).
pub const MOVED_MODULES: &[(&str, &str)] = &[
    ("a1z26", "a1z26.encode is now encode.a1z26; a1z26.decode is now encode.from_a1z26"),
    ("abbreviate", "abbreviate.number is now numbers.abbreviate"),
    ("abcoulomb", "units.convert(x, \"abcoulomb\", \"coulomb\")"),
    ("absolutezero_c", "constants.value(\"absolute_zero_celsius\")"),
    ("acceleration", "acceleration.g_to_mps2 is now units.convert(x, \"standardgravity\", \"m/s2\"); acceleration.mps2_to_g is now units.convert(x, \"m/s2\", \"standardgravity\")"),
    ("acre", "units.convert(x, \"acre\", \"squaremetre\")"),
    ("acrefoot", "units.convert(x, \"acrefoot\", \"litre\")"),
    ("acronym", "acronym.of is now str.acronym"),
    ("actus_roman", "units.convert(x, \"actus_roman\", \"metre\")"),
    ("adler", "adler.value is now hash.adler32"),
    ("agate", "units.convert(x, \"agate\", \"millimetre\")"),
    ("age", "age.years is now clock.age"),
    ("ahyper", "ahyper.asinh is now math.asinh; ahyper.acosh is now math.acosh; ahyper.atanh is now math.atanh"),
    ("align", "align.up is now bits.align_up; align.down is now bits.align_down"),
    ("aliquot", "aliquot.is_abundant is now numbers.is_abundant; aliquot.is_deficient is now numbers.is_deficient; aliquot.is_perfect is now numbers.is_perfect"),
    ("amicable", "amicable.are is now numbers.amicable"),
    ("amperehour", "units.convert(x, \"amperehour\", \"coulomb\")"),
    ("amphora_roman", "units.convert(x, \"amphora_roman\", \"litre\")"),
    ("anagram", "anagram.of is now str.is_anagram"),
    ("angle", "angle.to_radians is now math.radians; angle.to_degrees is now math.degrees; angle.normalize is now math.normalize_angle"),
    ("angstrom", "units.convert(x, \"angstrom\", \"metre\")"),
    ("annuity", "annuity.present_value is now finance.annuity"),
    ("annulus", "annulus.area is now geom.annulus_area"),
    ("anomalistic_year", "units.convert(x, \"anomalistic_year\", \"second\")"),
    ("apery", "constants.value(\"apery\")"),
    ("approx", "approx.equal is now math.approx_equal"),
    ("apr", "apr.to_monthly is now finance.monthly_rate; apr.to_annual is now finance.annual_rate"),
    ("arcminute", "units.convert(x, \"arcminute\", \"degree\")"),
    ("arcsecond", "units.convert(x, \"arcsecond\", \"degree\")"),
    ("are", "units.convert(x, \"are\", \"squaremetre\")"),
    ("area", "area.sqm_to_sqft is now units.convert(x, \"squaremetre\", \"squarefoot\"); area.sqft_to_sqm is now units.convert(x, \"squarefoot\", \"squaremetre\"); area.acre_to_sqm is now units.convert(x, \"acre\", \"squaremetre\"); area.sqm_to_acre is now units.convert(x, \"squaremetre\", \"acre\") …"),
    ("area2", "area2.acres_to_hectares is now units.convert(x, \"acre\", \"hectare\"); area2.hectares_to_acres is now units.convert(x, \"hectare\", \"acre\"); area2.sqkm_to_sqmi is now units.convert(x, \"squarekilometre\", \"squaremile\"); area2.sqmi_to_sqkm is now units.convert(x, \"squaremile\", \"squarekilometre\")"),
    ("arithseries", "arithseries.sum is now numbers.arithmetic_sum"),
    ("armstrong", "armstrong.is is now numbers.is_armstrong"),
    ("arshin", "units.convert(x, \"arshin\", \"metre\")"),
    ("ascii", "ascii.is_digit is now str.is_digit; ascii.is_alpha is now str.is_alpha; ascii.is_space is now str.is_space; ascii.is_upper is now str.is_upper …"),
    ("aspect", "aspect.ratio is now geom.aspect_ratio"),
    ("astro", "astro.au_to_km is now units.convert(x, \"astronomicalunit\", \"kilometre\"); astro.km_to_au is now units.convert(x, \"kilometre\", \"astronomicalunit\"); astro.ly_to_km is now units.convert(x, \"lightyear\", \"kilometre\"); astro.km_to_ly is now units.convert(x, \"kilometre\", \"lightyear\")"),
    ("astronomicalunit", "units.convert(x, \"astronomicalunit\", \"metre\")"),
    ("atbash", "atbash.apply is now encode.atbash"),
    ("atmosphere", "units.convert(x, \"atmosphere\", \"pascal\")"),
    ("atmosphere_const", "constants.value(\"standard_atmosphere\")"),
    ("atomicmassunit", "units.convert(x, \"atomicmassunit\", \"kilogram\")"),
    ("attometre", "units.convert(x, \"attometre\", \"metre\")"),
    ("aune", "units.convert(x, \"aune\", \"metre\")"),
    ("autonomy", "autonomy.distance is now elec.range"),
    ("avgword", "avgword.average is now str.average_word"),
    ("avogadro_const", "constants.value(\"avogadro\")"),
    ("backhouse", "constants.value(\"backhouse\")"),
    ("bale", "units.convert(x, \"bale\", \"kilogram\")"),
    ("banana_dose", ""),
    ("bankers", "bankers.round is now math.round_bankers"),
    ("bar", "units.convert(x, \"bar\", \"pascal\")"),
    ("barleycorn", "units.convert(x, \"barleycorn\", \"metre\")"),
    ("barn", "units.convert(x, \"barn\", \"squaremetre\")"),
    ("barrel_imp", "units.convert(x, \"barrel_imp\", \"litre\")"),
    ("barrel_oil", "units.convert(x, \"barrel_oil\", \"litre\")"),
    ("barrel_us", "units.convert(x, \"barrel_us\", \"litre\")"),
    ("barreloilperday", "units.convert(x, \"barreloilperday\", \"cubicmetrepersecond\")"),
    ("barye", "units.convert(x, \"barye\", \"pascal\")"),
    ("base", "base.to is now numbers.to_base; base.from is now numbers.from_base"),
    ("base32", "base32.encode is now encode.base32; base32.decode is now encode.from_base32"),
    ("battery", "battery.runtime is now elec.battery_runtime"),
    ("bearing", "bearing.between is now geo.bearing"),
    ("beaufort", "beaufort.from_kmh is now weather.beaufort"),
    ("beaufort_approx", ""),
    ("bin", "bin.encode is now encode.binary; bin.decode is now encode.from_binary"),
    ("binarydegree", "units.convert(x, \"binarydegree\", \"degree\")"),
    ("bit", "units.convert(x, \"bit\", \"byte\")"),
    ("blink", "units.convert(x, \"blink\", \"second\")"),
    ("bmi", "bmi.value is now health.bmi; bmi.category is now health.bmi_category"),
    ("bmr", "bmr.men is now health.bmr_men; bmr.women is now health.bmr_women"),
    ("boardfoot", "units.convert(x, \"boardfoot\", \"litre\")"),
    ("bohrmagneton", "constants.value(\"bohr_magneton\")"),
    ("bohrradius", "units.convert(x, \"bohrradius\", \"metre\")"),
    ("boltzmann", "constants.value(\"boltzmann\")"),
    ("bpm_freq", "units.convert(x, \"bpm\", \"hertz\")"),
    ("braccio", "units.convert(x, \"braccio\", \"metre\")"),
    ("breakeven", "breakeven.units is now finance.breakeven"),
    ("britishthermalunit", "units.convert(x, \"britishthermalunit\", \"joule\")"),
    ("brun", "constants.value(\"brun\")"),
    ("btuperhour", "units.convert(x, \"btuperhour\", \"watt\")"),
    ("bucket", "units.convert(x, \"bucket\", \"litre\")"),
    ("buoyancy", "buoyancy.force is now physics.buoyancy"),
    ("bushel_imp", "units.convert(x, \"bushel_imp\", \"litre\")"),
    ("bushel_us", "units.convert(x, \"bushel_us\", \"litre\")"),
    ("butt_vol", "units.convert(x, \"butt\", \"litre\")"),
    ("byteops", "byteops.high is now bits.high_byte; byteops.low is now bits.low_byte"),
    ("cable", "units.convert(x, \"cable\", \"metre\")"),
    ("caesar", "caesar.encode is now encode.caesar; caesar.decode is now encode.from_caesar"),
    ("cahen", "constants.value(\"cahen\")"),
    ("caliber", "units.convert(x, \"caliber\", \"metre\")"),
    ("calorie", "units.convert(x, \"calorie\", \"joule\")"),
    ("caloriepersecond", "units.convert(x, \"caloriepersecond\", \"watt\")"),
    ("candy_mass", "units.convert(x, \"candy\", \"kilogram\")"),
    ("canna", "units.convert(x, \"canna\", \"metre\")"),
    ("capacitors", "capacitors.series2 is now elec.capacitors_series; capacitors.parallel2 is now elec.capacitors_parallel"),
    ("caps", "caps.first is now str.capitalize"),
    ("carat", "units.convert(x, \"carat\", \"kilogram\")"),
    ("cardtype", "cardtype.of is now valid.card_type"),
    ("carucate", "units.convert(x, \"carucate\", \"squaremetre\")"),
    ("case", "case.title is now str.title; case.snake is now str.snake; case.camel is now str.camel; case.kebab is now str.kebab"),
    ("catalan", "constants.value(\"catalan\")"),
    ("catty", "units.convert(x, \"catty\", \"kilogram\")"),
    ("cbrt2", "constants.value(\"cbrt2\")"),
    ("celsiusheatunit", "units.convert(x, \"celsiusheatunit\", \"joule\")"),
    ("centesimalminute", "units.convert(x, \"centesimalminute\", \"degree\")"),
    ("centesimalsecond", "units.convert(x, \"centesimalsecond\", \"degree\")"),
    ("centiare", "units.convert(x, \"centiare\", \"squaremetre\")"),
    ("centigram", "units.convert(x, \"centigram\", \"kilogram\")"),
    ("centilitre", "units.convert(x, \"centilitre\", \"litre\")"),
    ("centimetre", "units.convert(x, \"centimetre\", \"metre\")"),
    ("centipoise", "units.convert(x, \"centipoise\", \"pascalsecond\")"),
    ("centistokes", "units.convert(x, \"centistokes\", \"squaremetrepersecond\")"),
    ("cents", "cents.to_cents is now finance.to_cents; cents.from_cents is now finance.from_cents"),
    ("century", "units.convert(x, \"century\", \"second\")"),
    ("cerp", "cerp.of is now math.cerp"),
    ("chain", "units.convert(x, \"chain\", \"metre\")"),
    ("chi_chinese", "units.convert(x, \"chi_chinese\", \"metre\")"),
    ("choose", "choose.combinations is now numbers.combinations; choose.permutations is now numbers.permutations"),
    ("cicero", "units.convert(x, \"cicero\", \"millimetre\")"),
    ("circle", "circle.area is now geom.circle_area; circle.circumference is now geom.circle_circumference; circle.diameter is now geom.circle_diameter"),
    ("circularmil", "units.convert(x, \"circularmil\", \"squaremetre\")"),
    ("clamp01", "clamp01.of is now math.clamp01"),
    ("clampf", "clampf.between is now math.clamp"),
    ("clampint", "clampint.between is now math.clamp_int"),
    ("clap", ""),
    ("clove", "units.convert(x, \"clove\", \"kilogram\")"),
    ("coffeespoon", "units.convert(x, \"coffeespoon\", \"millilitre\")"),
    ("coin", "coin.flip is now pick.coin"),
    ("collatz", "collatz.steps is now numbers.collatz_steps"),
    ("collatzmax", "collatzmax.peak is now numbers.collatz_peak"),
    ("commission", "commission.of is now finance.commission"),
    ("compare", "compare.of is now math.compare"),
    ("compass", "compass.direction is now geo.compass"),
    ("complex", "complex.abs is now math.complex_abs; complex.arg is now math.complex_arg"),
    ("cone", "cone.volume is now geom.cone_volume; cone.surface is now geom.cone_surface"),
    ("congius", "units.convert(x, \"congius\", \"litre\")"),
    ("consonants", "consonants.count is now str.count_consonants"),
    ("contrast", "contrast.ratio is now color.contrast"),
    ("conwayconstant", "constants.value(\"conway\")"),
    ("cooking", "cooking.tbsp_to_ml is now units.convert(x, \"tablespoon\", \"millilitre\"); cooking.ml_to_tbsp is now units.convert(x, \"millilitre\", \"tablespoon\"); cooking.tsp_to_ml is now units.convert(x, \"teaspoon\", \"millilitre\"); cooking.ml_to_tsp is now units.convert(x, \"millilitre\", \"teaspoon\")"),
    ("coprime", "coprime.are is now numbers.coprime"),
    ("cord", "units.convert(x, \"cord\", \"litre\")"),
    ("count", "count.words is now str.count_words; count.lines is now str.count_lines; count.chars is now str.count_chars; count.vowels is now str.count_vowels"),
    ("crc", "crc.value is now hash.crc32"),
    ("crinal", "units.convert(x, \"crinal\", \"newton\")"),
    ("crumb", "units.convert(x, \"crumb\", \"byte\")"),
    ("cubiccentimetre", "units.convert(x, \"cubiccentimetre\", \"litre\")"),
    ("cubicfoot", "units.convert(x, \"cubicfoot\", \"litre\")"),
    ("cubicfootperminute", "units.convert(x, \"cubicfootperminute\", \"cubicmetrepersecond\")"),
    ("cubicfootpersecond", "units.convert(x, \"cubicfootpersecond\", \"cubicmetrepersecond\")"),
    ("cubicinch", "units.convert(x, \"cubicinch\", \"litre\")"),
    ("cubicmetre", "units.convert(x, \"cubicmetre\", \"litre\")"),
    ("cubicmetreperhour", "units.convert(x, \"cubicmetreperhour\", \"cubicmetrepersecond\")"),
    ("cubicyard", "units.convert(x, \"cubicyard\", \"litre\")"),
    ("cubit", "units.convert(x, \"cubit\", \"metre\")"),
    ("cuboid", "cuboid.volume is now geom.cuboid_volume; cuboid.surface is now geom.cuboid_surface"),
    ("cuerda", "units.convert(x, \"cuerda\", \"squaremetre\")"),
    ("cun_chinese", "units.convert(x, \"cun_chinese\", \"metre\")"),
    ("cup_metric", "units.convert(x, \"cup_metric\", \"litre\")"),
    ("cup_us", "units.convert(x, \"cup_us\", \"litre\")"),
    ("curie", "units.convert(x, \"curie\", \"becquerel\")"),
    ("curve", "curve.grade is now stats.curve"),
    ("cyathus", "units.convert(x, \"cyathus\", \"litre\")"),
    ("cycle", "cycle.index is now math.cycle_index"),
    ("cyclepersecond", "units.convert(x, \"cyclepersecond\", \"hertz\")"),
    ("cylinder", "cylinder.volume is now geom.cylinder_volume; cylinder.surface is now geom.cylinder_surface"),
    ("dash_cook", "units.convert(x, \"dash\", \"millilitre\")"),
    ("datarate", "datarate.mbps_to_mbs is now units.convert(x, \"mbps\", \"mb/s\"); datarate.mbs_to_mbps is now units.convert(x, \"mb/s\", \"mbps\")"),
    ("date2", "date2.day_of_year is now clock.day_of_year; date2.weekday_num is now clock.weekday_number; date2.days_in_year is now clock.days_in_year"),
    ("day", "units.convert(x, \"day\", \"second\")"),
    ("decade", "units.convert(x, \"decade\", \"second\")"),
    ("decagram", "units.convert(x, \"decagram\", \"kilogram\")"),
    ("decalitre", "units.convert(x, \"decalitre\", \"litre\")"),
    ("decametre", "units.convert(x, \"decametre\", \"metre\")"),
    ("decay", "decay.amount is now physics.decay"),
    ("decigram", "units.convert(x, \"decigram\", \"kilogram\")"),
    ("decilitre", "units.convert(x, \"decilitre\", \"litre\")"),
    ("decimetre", "units.convert(x, \"decimetre\", \"metre\")"),
    ("dedup", "dedup.chars is now str.dedup"),
    ("density", "density.gcm3_to_kgm3 is now units.convert(x, \"g/cm3\", \"kg/m3\"); density.kgm3_to_gcm3 is now units.convert(x, \"kg/m3\", \"g/cm3\")"),
    ("depreciation", "depreciation.straight_line is now finance.depreciation"),
    ("dessertspoon", "units.convert(x, \"dessertspoon\", \"millilitre\")"),
    ("deviccoconst", "constants.value(\"devicci\")"),
    ("dewpoint", "dewpoint.of is now weather.dew_point"),
    ("dice", "dice.roll is now pick.dice; dice.many is now pick.dice_many"),
    ("didotpoint", "units.convert(x, \"didotpoint\", \"millimetre\")"),
    ("digit", "units.convert(x, \"digit\", \"metre\")"),
    ("digitroot", "digitroot.of is now numbers.digital_root"),
    ("digits", "digits.sum is now numbers.digit_sum; digits.count is now numbers.digit_count; digits.reverse is now numbers.reverse_digits"),
    ("digitsonly", "digitsonly.of is now str.digits_only"),
    ("discount", "discount.apply is now finance.discount; discount.saved is now finance.discount_saved"),
    ("disemvowel", "disemvowel.of is now str.remove_vowels"),
    ("divisible", "divisible.by is now numbers.divisible"),
    ("djb2", "djb2.hash is now hash.djb2"),
    ("doppler", "doppler.observed is now physics.doppler"),
    ("dosage", "dosage.by_weight is now health.dosage"),
    ("dotcase", "dotcase.of is now str.dot_case"),
    ("dram", "units.convert(x, \"dram\", \"kilogram\")"),
    ("dram_fluid", "units.convert(x, \"dram_fluid\", \"litre\")"),
    ("drop_cook", ""),
    ("drop_vol", "units.convert(x, \"drop\", \"litre\")"),
    ("dunam", "units.convert(x, \"dunam\", \"squaremetre\")"),
    ("duration", "duration.human is now clock.human"),
    ("dword", "units.convert(x, \"dword\", \"byte\")"),
    ("dyne", "units.convert(x, \"dyne\", \"newton\")"),
    ("dynecentimetre", "units.convert(x, \"dynecentimetre\", \"newtonmetre\")"),
    ("dynecm2", "units.convert(x, \"dynecm2\", \"pascal\")"),
    ("ean", "ean.check_digit is now valid.ean_check_digit"),
    ("earthgravity", ""),
    ("earthmass", "units.convert(x, \"earthmass\", \"kilogram\")"),
    ("earthradius", "units.convert(x, \"earthradius\", \"metre\")"),
    ("efficiency", "efficiency.percent is now physics.efficiency"),
    ("elapsed", "elapsed.percent is now clock.elapsed_percent"),
    ("electronmass", "units.convert(x, \"electronmass\", \"kilogram\")"),
    ("electronmass_const", "constants.value(\"electron_mass\")"),
    ("electronvolt", "units.convert(x, \"electronvolt\", \"joule\")"),
    ("electronvolt_const", "constants.value(\"electronvolt\")"),
    ("elementarycharge", "units.convert(x, \"elementarycharge\", \"coulomb\")"),
    ("elementarycharge_const", "constants.value(\"elementary_charge\")"),
    ("ell", "units.convert(x, \"ell\", \"metre\")"),
    ("ellipse", "ellipse.area is now geom.ellipse_area; ellipse.perimeter is now geom.ellipse_perimeter"),
    ("ellipsoid", "ellipsoid.volume is now geom.ellipsoid_volume"),
    ("em_typo", "units.convert(x, \"em\", \"millimetre\")"),
    ("emissions", "emissions.from_km is now weather.emissions"),
    ("en_typo", "units.convert(x, \"en\", \"millimetre\")"),
    ("endian", "endian.swap16 is now bits.swap16; endian.swap32 is now bits.swap32"),
    ("energy", "energy.joule_to_calorie is now units.convert(x, \"joule\", \"calorie\"); energy.calorie_to_joule is now units.convert(x, \"calorie\", \"joule\"); energy.kwh_to_joule is now units.convert(x, \"kilowatthour\", \"joule\"); energy.joule_to_kwh is now units.convert(x, \"joule\", \"kilowatthour\")"),
    ("enzymeunit", "units.convert(x, \"enzymeunit\", \"katal\")"),
    ("ephah", "units.convert(x, \"ephah\", \"litre\")"),
    ("erdosborwein", "constants.value(\"erdos_borwein\")"),
    ("erf", "erf.of is now math.erf"),
    ("erg", "units.convert(x, \"erg\", \"joule\")"),
    ("ergpersecond", "units.convert(x, \"ergpersecond\", \"watt\")"),
    ("escape", "escape.velocity is now physics.escape_velocity"),
    ("eulergamma", "constants.value(\"euler_gamma\")"),
    ("eulernumber", "constants.value(\"e\")"),
    ("exabyte", "units.convert(x, \"exabyte\", \"byte\")"),
    ("expandtabs", "expandtabs.of is now str.expand_tabs"),
    ("factor", "factor.count is now numbers.divisor_count; factor.sum is now numbers.divisor_sum"),
    ("faraday_const", "constants.value(\"faraday\")"),
    ("faradayconstant_c", "units.convert(x, \"faraday\", \"coulomb\")"),
    ("fathom", "units.convert(x, \"fathom\", \"metre\")"),
    ("feigenbaumalpha", "constants.value(\"feigenbaum_alpha\")"),
    ("feigenbaumdelta", "constants.value(\"feigenbaum_delta\")"),
    ("femtometre", "units.convert(x, \"femtometre\", \"metre\")"),
    ("fermi", "units.convert(x, \"fermi\", \"metre\")"),
    ("fib", "fib.at is now numbers.fibonacci"),
    ("finance2", "finance2.cagr is now finance.cagr; finance2.pv is now finance.pv; finance2.fv is now finance.fv; finance2.effective_rate is now finance.effective_rate …"),
    ("finestructure", "constants.value(\"fine_structure\")"),
    ("finger", "units.convert(x, \"finger\", \"metre\")"),
    ("firkin", "units.convert(x, \"firkin\", \"litre\")"),
    ("firkin_mass", "units.convert(x, \"firkin_mass\", \"kilogram\")"),
    ("fizzbuzz", ""),
    ("flow", "flow.lpm_to_m3h is now units.convert(x, \"litreperminute\", \"cubicmetreperhour\"); flow.m3h_to_lpm is now units.convert(x, \"cubicmetreperhour\", \"litreperminute\")"),
    ("fluidounce_imp", "units.convert(x, \"fluidounce_imp\", \"litre\")"),
    ("fluidounce_us", "units.convert(x, \"fluidounce_us\", \"litre\")"),
    ("fnv", "fnv.hash is now hash.fnv"),
    ("foiasconst", "constants.value(\"foias\")"),
    ("foot", "units.convert(x, \"foot\", \"metre\")"),
    ("footcandle", "units.convert(x, \"footcandle\", \"lux\")"),
    ("footofwater", "units.convert(x, \"footofwater\", \"pascal\")"),
    ("footperminute", "units.convert(x, \"footperminute\", \"metrepersecond\")"),
    ("footpersecond", "units.convert(x, \"footpersecond\", \"metrepersecond\")"),
    ("footpersecondsquared", "units.convert(x, \"footpersecondsquared\", \"metrepersecondsquared\")"),
    ("footpound", "units.convert(x, \"footpound\", \"joule\")"),
    ("footpoundal", "units.convert(x, \"footpoundal\", \"joule\")"),
    ("footpoundpersecond", "units.convert(x, \"footpoundpersecond\", \"watt\")"),
    ("force", "force.newton_to_lbf is now units.convert(x, \"newton\", \"poundforce\"); force.lbf_to_newton is now units.convert(x, \"poundforce\", \"newton\")"),
    ("fortnight", "units.convert(x, \"fortnight\", \"second\")"),
    ("frac", "frac.part is now math.fraction_part; frac.whole is now math.whole_part"),
    ("fraction", "fraction.to_decimal is now numbers.fraction_to_decimal; fraction.simplify is now numbers.simplify_fraction"),
    ("franklin", "units.convert(x, \"franklin\", \"coulomb\")"),
    ("freefall", "freefall.velocity is now physics.fall_velocity; freefall.distance is now physics.fall_distance"),
    ("frequency", "frequency.hz_to_rpm is now units.convert(x, \"hertz\", \"rpm\"); frequency.rpm_to_hz is now units.convert(x, \"rpm\", \"hertz\")"),
    ("frustum", "frustum.volume is now geom.frustum_volume"),
    ("fuel", "fuel.mpg_to_l100km is now units.convert(x, \"mpg\", \"l/100km\"); fuel.l100km_to_mpg is now units.convert(x, \"l/100km\", \"mpg\")"),
    ("funt", "units.convert(x, \"funt\", \"kilogram\")"),
    ("furlong", "units.convert(x, \"furlong\", \"metre\")"),
    ("furlongperfortnight", ""),
    ("gal_accel", "units.convert(x, \"galileo\", \"metrepersecondsquared\")"),
    ("gallon_imp", "units.convert(x, \"gallon_imp\", \"litre\")"),
    ("gallon_us", "units.convert(x, \"gallon_us\", \"litre\")"),
    ("gallonusperminute", "units.convert(x, \"gallonusperminute\", \"cubicmetrepersecond\")"),
    ("gamma_mag", "units.convert(x, \"gamma\", \"tesla\")"),
    ("gammaf", "gammaf.of is now math.gamma"),
    ("gasconstant", "constants.value(\"gas\")"),
    ("gauss", "gauss.pdf is now math.gauss"),
    ("gauss_const", "constants.value(\"gauss\")"),
    ("gauss_mag", "units.convert(x, \"gauss\", \"tesla\")"),
    ("gear", "gear.ratio is now physics.gear_ratio"),
    ("gelfond", "constants.value(\"gelfond\")"),
    ("gelfondschneider", "constants.value(\"gelfond_schneider\")"),
    ("geoseries", "geoseries.sum is now numbers.geometric_sum"),
    ("gforce", "gforce.turn is now physics.g_force"),
    ("ghurry", "units.convert(x, \"ghurry\", \"second\")"),
    ("gibibyte", "units.convert(x, \"gibibyte\", \"byte\")"),
    ("gigabecquerel", "units.convert(x, \"gigabecquerel\", \"becquerel\")"),
    ("gigabit", "units.convert(x, \"gigabit\", \"byte\")"),
    ("gigabyte", "units.convert(x, \"gigabyte\", \"byte\")"),
    ("gigahertz", "units.convert(x, \"gigahertz\", \"hertz\")"),
    ("gigajoule", "units.convert(x, \"gigajoule\", \"joule\")"),
    ("gigametre", "units.convert(x, \"gigametre\", \"metre\")"),
    ("gigapascal", "units.convert(x, \"gigapascal\", \"pascal\")"),
    ("gigawatt", "units.convert(x, \"gigawatt\", \"watt\")"),
    ("gill_imp", "units.convert(x, \"gill_imp\", \"litre\")"),
    ("gill_us", "units.convert(x, \"gill_us\", \"litre\")"),
    ("glaisher", "constants.value(\"glaisher\")"),
    ("glucose", "glucose.mgdl_to_mmol is now health.glucose_mmol; glucose.mmol_to_mgdl is now health.glucose_mgdl"),
    ("go_japanese", "units.convert(x, \"go_japanese\", \"litre\")"),
    ("goldenangle", "constants.value(\"golden_angle\")"),
    ("golombdickman", "constants.value(\"golomb_dickman\")"),
    ("gpa", "gpa.from_percent is now stats.gpa"),
    ("grade", "grade.letter is now stats.letter_grade"),
    ("gradian", "units.convert(x, \"gradian\", \"degree\")"),
    ("gradus_roman", "units.convert(x, \"gradus_roman\", \"metre\")"),
    ("grain", "units.convert(x, \"grain\", \"kilogram\")"),
    ("gram", "units.convert(x, \"gram\", \"kilogram\")"),
    ("gramforce", "units.convert(x, \"gramforce\", \"newton\")"),
    ("gramforcecentimetre", "units.convert(x, \"gramforcecentimetre\", \"newtonmetre\")"),
    ("grampercubiccentimetre", "units.convert(x, \"grampercubiccentimetre\", \"kilogrampercubicmetre\")"),
    ("gramperlitre", "units.convert(x, \"gramperlitre\", \"kilogrampercubicmetre\")"),
    ("gravitationalconst", "constants.value(\"gravitational\")"),
    ("gravity", "gravity.on is now physics.gravity_on"),
    ("gravityceres", "constants.value(\"gravity_ceres\")"),
    ("gravityeuropa", "constants.value(\"gravity_europa\")"),
    ("gravityganymede", "constants.value(\"gravity_ganymede\")"),
    ("gravityio", "constants.value(\"gravity_io\")"),
    ("gravityjupiter", "constants.value(\"gravity_jupiter\")"),
    ("gravitymars", "constants.value(\"gravity_mars\")"),
    ("gravitymercury", "constants.value(\"gravity_mercury\")"),
    ("gravitymoon", "constants.value(\"gravity_moon\")"),
    ("gravityneptune", "constants.value(\"gravity_neptune\")"),
    ("gravitypluto", "constants.value(\"gravity_pluto\")"),
    ("gravitysaturn", "constants.value(\"gravity_saturn\")"),
    ("gravitysun", "constants.value(\"gravity_sun\")"),
    ("gravitytitan", "constants.value(\"gravity_titan\")"),
    ("gravityuranus", "constants.value(\"gravity_uranus\")"),
    ("gravityvenus", "constants.value(\"gravity_venus\")"),
    ("gray_dose", "units.convert(x, \"gray\", \"gray\")"),
    ("graycode", "graycode.encode is now bits.gray; graycode.decode is now bits.from_gray"),
    ("growth", "growth.amount is now finance.growth"),
    ("halflife", "halflife.remaining is now physics.half_life"),
    ("hamming", "hamming.distance is now str.hamming"),
    ("hand", "units.convert(x, \"hand\", \"metre\")"),
    ("happy", "happy.is is now numbers.is_happy"),
    ("harmonic", "harmonic.number is now numbers.harmonic"),
    ("hartree", "units.convert(x, \"hartree\", \"joule\")"),
    ("health2", "health2.bsa is now health.bsa; health2.waist_hip is now health.waist_hip; health2.target_hr is now health.target_hr; health2.calories_walking is now health.calories_walking …"),
    ("heartrate", "heartrate.max is now health.max_heart_rate; heartrate.zone is now health.heart_zone"),
    ("heat", "heat.index is now weather.heat_index"),
    ("hectare", "units.convert(x, \"hectare\", \"squaremetre\")"),
    ("hectogram", "units.convert(x, \"hectogram\", \"kilogram\")"),
    ("hectolitre", "units.convert(x, \"hectolitre\", \"litre\")"),
    ("hectometre", "units.convert(x, \"hectometre\", \"metre\")"),
    ("hectopascal", "units.convert(x, \"hectopascal\", \"pascal\")"),
    ("hex", "hex.encode is now encode.hex; hex.decode is now encode.from_hex"),
    ("hexagon", "hexagon.area is now geom.hexagon_area"),
    ("hexagonal", "hexagonal.number is now numbers.hexagonal"),
    ("hexcolor", "hexcolor.valid is now valid.hex_color"),
    ("hide", "units.convert(x, \"hide\", \"squaremetre\")"),
    ("hin", "units.convert(x, \"hin\", \"litre\")"),
    ("hogshead", "units.convert(x, \"hogshead\", \"litre\")"),
    ("horsepower_electric", "units.convert(x, \"horsepower_electric\", \"watt\")"),
    ("horsepower_mech", "units.convert(x, \"horsepower_mech\", \"watt\")"),
    ("horsepower_metric", "units.convert(x, \"horsepower_metric\", \"watt\")"),
    ("horsepowerhour", "units.convert(x, \"horsepowerhour\", \"joule\")"),
    ("hour", "units.convert(x, \"hour\", \"second\")"),
    ("hourangle", "units.convert(x, \"hourangle\", \"degree\")"),
    ("html", "html.escape is now encode.html; html.unescape is now encode.from_html"),
    ("hubbleconst", "constants.value(\"hubble\")"),
    ("humidex", "humidex.of is now weather.humidex"),
    ("hundredweight", "units.convert(x, \"hundredweight\", \"kilogram\")"),
    ("hyper", "hyper.sinh is now math.sinh; hyper.cosh is now math.cosh; hyper.tanh is now math.tanh"),
    ("hypot3", "hypot3.of is now math.hypot3"),
    ("idealweight", "idealweight.for_height is now health.ideal_weight"),
    ("impulse", "impulse.of is now physics.impulse"),
    ("inch", "units.convert(x, \"inch\", \"metre\")"),
    ("inchpersecond", "units.convert(x, \"inchpersecond\", \"metrepersecond\")"),
    ("inchpersecondsquared", "units.convert(x, \"inchpersecondsquared\", \"metrepersecondsquared\")"),
    ("incline", "incline.percent_to_degrees is now geom.incline_degrees; incline.degrees_to_percent is now geom.incline_percent"),
    ("indent", "indent.by is now str.indent"),
    ("inflation", "inflation.adjust is now finance.inflation_adjust"),
    ("inhg", "units.convert(x, \"inhg\", \"pascal\")"),
    ("initials", "initials.of is now str.initials"),
    ("interest", "interest.simple is now finance.simple_interest; interest.compound is now finance.compound_interest"),
    ("inwater", "units.convert(x, \"inwater\", \"pascal\")"),
    ("ipv4", "ipv4.valid is now valid.ipv4"),
    ("isbn", "isbn.valid is now valid.isbn"),
    ("ispow2", "ispow2.of is now bits.is_pow2"),
    ("isqrt", "isqrt.of is now math.isqrt"),
    ("jeroboam", "units.convert(x, \"jeroboam\", \"litre\")"),
    ("jiffy_time", "units.convert(x, \"jiffy\", \"second\")"),
    ("jigger", "units.convert(x, \"jigger\", \"litre\")"),
    ("josephsonconst", "constants.value(\"josephson\")"),
    ("jupitermass", "units.convert(x, \"jupitermass\", \"kilogram\")"),
    ("katal", "units.convert(x, \"katal\", \"katal\")"),
    ("ke_time", "units.convert(x, \"ke\", \"second\")"),
    ("keel", "units.convert(x, \"keel\", \"kilogram\")"),
    ("ken_japanese", "units.convert(x, \"ken_japanese\", \"metre\")"),
    ("kgfcm2", "units.convert(x, \"kgfcm2\", \"pascal\")"),
    ("khinchin", "constants.value(\"khinchin\")"),
    ("kibibit", "units.convert(x, \"kibibit\", \"byte\")"),
    ("kibibyte", "units.convert(x, \"kibibyte\", \"byte\")"),
    ("kilderkin", "units.convert(x, \"kilderkin\", \"litre\")"),
    ("kilobecquerel", "units.convert(x, \"kilobecquerel\", \"becquerel\")"),
    ("kilobit", "units.convert(x, \"kilobit\", \"byte\")"),
    ("kilobyte", "units.convert(x, \"kilobyte\", \"byte\")"),
    ("kilocalorie", "units.convert(x, \"kilocalorie\", \"joule\")"),
    ("kiloelectronvolt", "units.convert(x, \"kiloelectronvolt\", \"joule\")"),
    ("kilogramforce", "units.convert(x, \"kilogramforce\", \"newton\")"),
    ("kilogramforcemetre", "units.convert(x, \"kilogramforcemetre\", \"newtonmetre\")"),
    ("kilogrampercubicmetre", "units.convert(x, \"kilogrampercubicmetre\", \"kilogrampercubicmetre\")"),
    ("kilohertz", "units.convert(x, \"kilohertz\", \"hertz\")"),
    ("kilojoule", "units.convert(x, \"kilojoule\", \"joule\")"),
    ("kilolitre", "units.convert(x, \"kilolitre\", \"litre\")"),
    ("kilolux", "units.convert(x, \"kilolux\", \"lux\")"),
    ("kilometre", "units.convert(x, \"kilometre\", \"metre\")"),
    ("kilomole", "units.convert(x, \"kilomole\", \"mole\")"),
    ("kilonewton", "units.convert(x, \"kilonewton\", \"newton\")"),
    ("kilonewtonmetre", "units.convert(x, \"kilonewtonmetre\", \"newtonmetre\")"),
    ("kilopascal", "units.convert(x, \"kilopascal\", \"pascal\")"),
    ("kilotonne", "units.convert(x, \"kilotonne\", \"kilogram\")"),
    ("kilotontnt", "units.convert(x, \"kilotontnt\", \"joule\")"),
    ("kilovoltampere", "units.convert(x, \"kilovoltampere\", \"watt\")"),
    ("kilowatt", "units.convert(x, \"kilowatt\", \"watt\")"),
    ("kilowatthour", "units.convert(x, \"kilowatthour\", \"joule\")"),
    ("kinematics", "kinematics.final_velocity is now physics.final_velocity; kinematics.distance is now physics.kinematic_distance"),
    ("kip", "units.convert(x, \"kip\", \"kilogram\")"),
    ("kipforce", "units.convert(x, \"kipforce\", \"newton\")"),
    ("kitchen", "kitchen.tsp_to_tbsp is now units.convert(x, \"teaspoon\", \"tablespoon\"); kitchen.tbsp_to_cup is now units.convert(x, \"tablespoon\", \"cup\"); kitchen.cup_to_floz is now units.convert(x, \"cup\", \"fluidounce\"); kitchen.floz_to_ml is now units.convert(x, \"fluidounce\", \"millilitre\") …"),
    ("klick", "units.convert(x, \"klick\", \"metre\")"),
    ("kmh", "units.convert(x, \"kmh\", \"metrepersecond\")"),
    ("kmperhourpersecond", "units.convert(x, \"kmperhourpersecond\", \"metrepersecondsquared\")"),
    ("kmperlitre", "units.convert(x, \"kmperlitre\", \"kmperlitre\")"),
    ("kmpersecond", "units.convert(x, \"kmpersecond\", \"metrepersecond\")"),
    ("knot", "units.convert(x, \"knot\", \"metrepersecond\")"),
    ("koku", "units.convert(x, \"koku\", \"litre\")"),
    ("ksi", "units.convert(x, \"ksi\", \"pascal\")"),
    ("lambda_vol", "units.convert(x, \"lambda\", \"litre\")"),
    ("laplacelimit", "constants.value(\"laplace_limit\")"),
    ("league", "units.convert(x, \"league\", \"metre\")"),
    ("leap", "leap.year is now clock.is_leap"),
    ("led", "led.resistor is now elec.led_resistor"),
    ("leet", ""),
    ("legua", "units.convert(x, \"legua\", \"metre\")"),
    ("lemniscate", "constants.value(\"lemniscate\")"),
    ("length", "length.meters_to_feet is now units.convert(x, \"metre\", \"foot\"); length.feet_to_meters is now units.convert(x, \"foot\", \"metre\"); length.km_to_miles is now units.convert(x, \"kilometre\", \"mile\"); length.miles_to_km is now units.convert(x, \"mile\", \"kilometre\")"),
    ("lens", "lens.focal is now physics.lens_focal; lens.diopter is now physics.lens_diopter"),
    ("lerp", "lerp.between is now math.lerp; lerp.map_range is now math.map_range"),
    ("lettersonly", "lettersonly.of is now str.letters_only"),
    ("levenshtein", "levenshtein.distance is now str.levenshtein"),
    ("li_chinese", "units.convert(x, \"li_chinese\", \"metre\")"),
    ("libra_roman", "units.convert(x, \"libra_roman\", \"kilogram\")"),
    ("lieb", "constants.value(\"lieb\")"),
    ("light", "light.speed is now constants.value(\"speed_of_light\") / 1000; light.time_to_travel is now physics.light_time; light.distance_in_lightyears is now units.convert(x, \"km\", \"lightyear\"); light.years_to_km is now units.convert(x, \"lightyear\", \"km\")"),
    ("lightminute", "units.convert(x, \"lightminute\", \"metre\")"),
    ("lightsecond", "units.convert(x, \"lightsecond\", \"metre\")"),
    ("lightyear", "units.convert(x, \"lightyear\", \"metre\")"),
    ("link", "units.convert(x, \"link\", \"metre\")"),
    ("litreatmosphere", "units.convert(x, \"litreatmosphere\", \"joule\")"),
    ("litreperhour", "units.convert(x, \"litreperhour\", \"cubicmetrepersecond\")"),
    ("litreperminute", "units.convert(x, \"litreperminute\", \"cubicmetrepersecond\")"),
    ("litrepersecond", "units.convert(x, \"litrepersecond\", \"cubicmetrepersecond\")"),
    ("litresper100km_inv", ""),
    ("ln10", "constants.value(\"ln10\")"),
    ("ln2", "constants.value(\"ln2\")"),
    ("loan", "loan.payment is now finance.loan_payment"),
    ("log10e", "constants.value(\"log10e\")"),
    ("log2e", "constants.value(\"log2e\")"),
    ("logic", "logic.xor is now bits.bool_xor; logic.implies is now bits.implies; logic.nand is now bits.nand; logic.nor is now bits.nor"),
    ("logs", "logs.two is now math.log2; logs.ten is now math.log10; logs.natural is now math.ln"),
    ("longton", "units.convert(x, \"longton\", \"kilogram\")"),
    ("lorem", "lorem.words is now pick.lorem"),
    ("lorentz", "lorentz.factor is now physics.lorentz"),
    ("lucas", "lucas.number is now numbers.lucas"),
    ("luhn", "luhn.valid is now valid.luhn"),
    ("lumenpersquaremetre", "units.convert(x, \"lumenpersquaremetre\", \"lux\")"),
    ("luminance", "luminance.of is now color.luminance"),
    ("lunardistance", "units.convert(x, \"lunardistance\", \"metre\")"),
    ("lusec", "units.convert(x, \"lusec\", \"watt\")"),
    ("lustrum", "units.convert(x, \"lustrum\", \"second\")"),
    ("lux", "lux.fc_to_lux is now units.convert(x, \"footcandle\", \"lux\"); lux.lux_to_fc is now units.convert(x, \"lux\", \"footcandle\")"),
    ("mac", "mac.valid is now valid.mac"),
    ("machstd", "units.convert(x, \"mach\", \"metrepersecond\")"),
    ("magnum", "units.convert(x, \"magnum\", \"litre\")"),
    ("map", "map.mercator_y is now geo.mercator_y; map.tile_x is now geo.tile_x; map.tile_y is now geo.tile_y"),
    ("markup", "markup.price is now finance.markup_price; markup.margin is now finance.markup_margin"),
    ("mask", "mask.all is now str.mask; mask.middle is now str.mask_middle"),
    ("maund", "units.convert(x, \"maund\", \"kilogram\")"),
    ("maxwell_mag", "units.convert(x, \"maxwell\", \"weber\")"),
    ("means", "means.of2 is now stats.mean2; means.geometric2 is now stats.geometric_mean2; means.harmonic2 is now stats.harmonic_mean2"),
    ("mebibit", "units.convert(x, \"mebibit\", \"byte\")"),
    ("mebibyte", "units.convert(x, \"mebibyte\", \"byte\")"),
    ("megabecquerel", "units.convert(x, \"megabecquerel\", \"becquerel\")"),
    ("megabit", "units.convert(x, \"megabit\", \"byte\")"),
    ("megabyte", "units.convert(x, \"megabyte\", \"byte\")"),
    ("megaelectronvolt", "units.convert(x, \"megaelectronvolt\", \"joule\")"),
    ("megahertz", "units.convert(x, \"megahertz\", \"hertz\")"),
    ("megajoule", "units.convert(x, \"megajoule\", \"joule\")"),
    ("megametre", "units.convert(x, \"megametre\", \"metre\")"),
    ("meganewton", "units.convert(x, \"meganewton\", \"newton\")"),
    ("megapascal", "units.convert(x, \"megapascal\", \"pascal\")"),
    ("megatonne", "units.convert(x, \"megatonne\", \"kilogram\")"),
    ("megatontnt", "units.convert(x, \"megatontnt\", \"joule\")"),
    ("megawatt", "units.convert(x, \"megawatt\", \"watt\")"),
    ("megawatthour", "units.convert(x, \"megawatthour\", \"joule\")"),
    ("methuselah", "units.convert(x, \"methuselah\", \"litre\")"),
    ("metreperminute", "units.convert(x, \"metreperminute\", \"metrepersecond\")"),
    ("microbar", "units.convert(x, \"microbar\", \"pascal\")"),
    ("microcoulomb", "units.convert(x, \"microcoulomb\", \"coulomb\")"),
    ("microcurie", "units.convert(x, \"microcurie\", \"becquerel\")"),
    ("microgram", "units.convert(x, \"microgram\", \"kilogram\")"),
    ("microjoule", "units.convert(x, \"microjoule\", \"joule\")"),
    ("microlitre", "units.convert(x, \"microlitre\", \"litre\")"),
    ("micromole", "units.convert(x, \"micromole\", \"mole\")"),
    ("micron", "units.convert(x, \"micron\", \"metre\")"),
    ("microsecond", "units.convert(x, \"microsecond\", \"second\")"),
    ("microtesla", "units.convert(x, \"microtesla\", \"tesla\")"),
    ("microwatt", "units.convert(x, \"microwatt\", \"watt\")"),
    ("midpoint", "midpoint.of is now vec.midpoint"),
    ("mil", "units.convert(x, \"mil\", \"metre\")"),
    ("mile", "units.convert(x, \"mile\", \"metre\")"),
    ("milepersecond", "units.convert(x, \"milepersecond\", \"metrepersecond\")"),
    ("milespergallon_imp", "units.convert(x, \"milespergallon_imp\", \"kmperlitre\")"),
    ("milespergallon_us", "units.convert(x, \"milespergallon_us\", \"kmperlitre\")"),
    ("milesperlitre", "units.convert(x, \"milesperlitre\", \"kmperlitre\")"),
    ("millennium", "units.convert(x, \"millennium\", \"second\")"),
    ("milleromanum", "units.convert(x, \"milleromanum\", \"metre\")"),
    ("milliamperehour", "units.convert(x, \"milliamperehour\", \"coulomb\")"),
    ("millibar", "units.convert(x, \"millibar\", \"pascal\")"),
    ("millicoulomb", "units.convert(x, \"millicoulomb\", \"coulomb\")"),
    ("millicurie", "units.convert(x, \"millicurie\", \"becquerel\")"),
    ("milligal", "units.convert(x, \"milligal\", \"metrepersecondsquared\")"),
    ("milligauss", "units.convert(x, \"milligauss\", \"tesla\")"),
    ("milligram", "units.convert(x, \"milligram\", \"kilogram\")"),
    ("millihertz", "units.convert(x, \"millihertz\", \"hertz\")"),
    ("millijoule", "units.convert(x, \"millijoule\", \"joule\")"),
    ("millilitre", "units.convert(x, \"millilitre\", \"litre\")"),
    ("millimetre", "units.convert(x, \"millimetre\", \"metre\")"),
    ("millimole", "units.convert(x, \"millimole\", \"mole\")"),
    ("millinewton", "units.convert(x, \"millinewton\", \"newton\")"),
    ("millipascalsecond", "units.convert(x, \"millipascalsecond\", \"pascalsecond\")"),
    ("milliradian", "units.convert(x, \"milliradian\", \"degree\")"),
    ("millisecond", "units.convert(x, \"millisecond\", \"second\")"),
    ("millitesla", "units.convert(x, \"millitesla\", \"tesla\")"),
    ("milliwatt", "units.convert(x, \"milliwatt\", \"watt\")"),
    ("millsconstant", "constants.value(\"mills\")"),
    ("milnato", "units.convert(x, \"milnato\", \"degree\")"),
    ("milphot", "units.convert(x, \"milphot\", \"lux\")"),
    ("milsoviet", "units.convert(x, \"milsoviet\", \"degree\")"),
    ("mina", "units.convert(x, \"mina\", \"kilogram\")"),
    ("minim_us", "units.convert(x, \"minim_us\", \"litre\")"),
    ("minmaxnorm", "minmaxnorm.of is now stats.normalize"),
    ("minute", "units.convert(x, \"minute\", \"second\")"),
    ("mite_mass", "units.convert(x, \"mite\", \"kilogram\")"),
    ("mmhg", "units.convert(x, \"mmhg\", \"pascal\")"),
    ("mmwater", "units.convert(x, \"mmwater\", \"pascal\")"),
    ("modius", "units.convert(x, \"modius\", \"litre\")"),
    ("modular", "modular.pow is now math.mod_pow"),
    ("modulo", "modulo.wrap is now math.wrap_int; modulo.floordiv is now math.floor_div"),
    ("molarvolume", "constants.value(\"molar_volume\")"),
    ("moment", "moment.of is now physics.moment"),
    ("moment_time", "units.convert(x, \"moment\", \"second\")"),
    ("momme", "units.convert(x, \"momme\", \"kilogram\")"),
    ("money", "money.format is now finance.format"),
    ("month", "month.name is now clock.month_name; month.days is now clock.month_days"),
    ("month_avg", "units.convert(x, \"month\", \"second\")"),
    ("morgen", "units.convert(x, \"morgen\", \"squaremetre\")"),
    ("morse", "morse.encode is now encode.morse; morse.decode is now encode.from_morse"),
    ("motion", "motion.speed is now physics.speed; motion.time is now physics.travel_time; motion.distance is now physics.travel_distance"),
    ("mph", "units.convert(x, \"mph\", \"metrepersecond\")"),
    ("multi", "multi.gcd3 is now math.gcd3; multi.lcm3 is now math.lcm3"),
    ("myriametre", "units.convert(x, \"myriametre\", \"metre\")"),
    ("nail", "units.convert(x, \"nail\", \"metre\")"),
    ("nanocoulomb", "units.convert(x, \"nanocoulomb\", \"coulomb\")"),
    ("nanoid", "nanoid.make is now pick.nanoid"),
    ("nanometre", "units.convert(x, \"nanometre\", \"metre\")"),
    ("nanomole", "units.convert(x, \"nanomole\", \"mole\")"),
    ("nanosecond", "units.convert(x, \"nanosecond\", \"second\")"),
    ("nato", "nato.encode is now encode.nato"),
    ("nautical", "nautical.nmi_to_km is now units.convert(x, \"nauticalmile\", \"kilometre\"); nautical.km_to_nmi is now units.convert(x, \"kilometre\", \"nauticalmile\")"),
    ("nauticalmile", "units.convert(x, \"nauticalmile\", \"metre\")"),
    ("nebuchadnezzar", "units.convert(x, \"nebuchadnezzar\", \"litre\")"),
    ("neutronmass", "constants.value(\"neutron_mass\")"),
    ("newtoncentimetre", "units.convert(x, \"newtoncentimetre\", \"newtonmetre\")"),
    ("nextpow2", "nextpow2.of is now bits.next_pow2"),
    ("ngon", "ngon.perimeter is now geom.ngon_perimeter; ngon.apothem is now geom.ngon_apothem"),
    ("nibble", "nibble.high is now bits.high_nibble; nibble.low is now bits.low_nibble"),
    ("niven", "constants.value(\"niven\")"),
    ("noggin", "units.convert(x, \"noggin\", \"litre\")"),
    ("normalize", "normalize.spaces is now str.normalize_spaces"),
    ("nospaces", "nospaces.of is now str.remove_spaces"),
    ("note", "note.frequency is now music.note_frequency; note.cents is now music.cents"),
    ("nox", "units.convert(x, \"nox\", \"lux\")"),
    ("nuclearmagneton", "constants.value(\"nuclear_magneton\")"),
    ("obol", "units.convert(x, \"obol\", \"kilogram\")"),
    ("octahedron", "octahedron.volume is now geom.octahedron_volume"),
    ("octant_angle", "units.convert(x, \"octant\", \"degree\")"),
    ("octet", "units.convert(x, \"octet\", \"byte\")"),
    ("odds", "odds.to_prob is now stats.odds_to_prob; odds.from_prob is now stats.prob_to_odds"),
    ("ohm", "ohm.voltage is now elec.voltage; ohm.current is now elec.current; ohm.resistance is now elec.resistance; ohm.power is now elec.power"),
    ("oka", "units.convert(x, \"oka\", \"kilogram\")"),
    ("oka_volume", "units.convert(x, \"oka_volume\", \"litre\")"),
    ("olympiad", "units.convert(x, \"olympiad\", \"second\")"),
    ("omegaconstant", "constants.value(\"omega\")"),
    ("omer", "units.convert(x, \"omer\", \"litre\")"),
    ("optics", "optics.magnification is now physics.magnification; optics.focal_from_radius is now physics.focal_from_radius; optics.power is now physics.optical_power; optics.snell is now physics.snell"),
    ("orbit", "orbit.period is now physics.orbit_period"),
    ("ordinal", "ordinal.of is now numbers.ordinal"),
    ("otp", "otp.code is now pick.otp"),
    ("ounce", "units.convert(x, \"ounce\", \"kilogram\")"),
    ("ounceforce", "units.convert(x, \"ounceforce\", \"newton\")"),
    ("ounceforceinch", "units.convert(x, \"ounceforceinch\", \"newtonmetre\")"),
    ("ouncepercubicinch", "units.convert(x, \"ouncepercubicinch\", \"kilogrampercubicmetre\")"),
    ("oven", ""),
    ("pace", "pace.minkm_to_kmh is now units.convert(x, \"min/km\", \"kmh\"); pace.kmh_to_minkm is now units.convert(x, \"kmh\", \"min/km\")"),
    ("padovan", "padovan.number is now numbers.padovan"),
    ("palindrome", "palindrome.text is now str.is_palindrome; palindrome.number is now numbers.is_palindrome"),
    ("palm", "units.convert(x, \"palm\", \"metre\")"),
    ("parallelogram", "parallelogram.area is now geom.parallelogram_area"),
    ("parity", "parity.is_even is now numbers.is_even; parity.is_odd is now numbers.is_odd"),
    ("parsec", "units.convert(x, \"parsec\", \"metre\")"),
    ("passus_roman", "units.convert(x, \"passus_roman\", \"metre\")"),
    ("password", "password.make is now pick.password"),
    ("pathcase", "pathcase.of is now str.path_case"),
    ("pebibyte", "units.convert(x, \"pebibyte\", \"byte\")"),
    ("peck_imp", "units.convert(x, \"peck_imp\", \"litre\")"),
    ("peck_us", "units.convert(x, \"peck_us\", \"litre\")"),
    ("pendulum", "pendulum.period is now physics.pendulum_period"),
    ("pennyweight", "units.convert(x, \"pennyweight\", \"kilogram\")"),
    ("pentagon", "pentagon.area is now geom.pentagon_area"),
    ("pentagonal", "pentagonal.number is now numbers.pentagonal"),
    ("percent", "percent.of is now math.percent_of; percent.change is now math.percent_change"),
    ("perch", "units.convert(x, \"perch\", \"metre\")"),
    ("perfect", "perfect.is is now numbers.is_perfect"),
    ("pes_roman", "units.convert(x, \"pes_roman\", \"metre\")"),
    ("petabyte", "units.convert(x, \"petabyte\", \"byte\")"),
    ("pferdestarke", "units.convert(x, \"pferdestarke\", \"watt\")"),
    ("ph", "ph.from_concentration is now chem.ph; ph.concentration is now chem.concentration_from_ph"),
    ("phi", "constants.value(\"golden_ratio\")"),
    ("phot", "units.convert(x, \"phot\", \"lux\")"),
    ("physics2", "physics2.energy_mass is now physics.energy_mass; physics2.photon_energy is now physics.photon_energy; physics2.de_broglie is now physics.de_broglie; physics2.coulomb is now physics.coulomb"),
    ("pica", "units.convert(x, \"pica\", \"metre\")"),
    ("picometre", "units.convert(x, \"picometre\", \"metre\")"),
    ("picosecond", "units.convert(x, \"picosecond\", \"second\")"),
    ("picul", "units.convert(x, \"picul\", \"kilogram\")"),
    ("pied_du_roi", "units.convert(x, \"pied_du_roi\", \"metre\")"),
    ("pieze", "units.convert(x, \"pieze\", \"pascal\")"),
    ("pig", ""),
    ("pinch_cook", "units.convert(x, \"pinch\", \"millilitre\")"),
    ("pint_imp", "units.convert(x, \"pint_imp\", \"litre\")"),
    ("pint_us", "units.convert(x, \"pint_us\", \"litre\")"),
    ("pisquared", "constants.value(\"pi_squared\")"),
    ("planck_time", "units.convert(x, \"planck_time\", \"second\")"),
    ("planckconst", "constants.value(\"planck\")"),
    ("plancklength", "units.convert(x, \"plancklength\", \"metre\")"),
    ("planckmass", "units.convert(x, \"planckmass\", \"kilogram\")"),
    ("plasticnumber", "constants.value(\"plastic_number\")"),
    ("plural", "plural.of is now str.plural"),
    ("point", "point.distance is now vec.distance; point.manhattan is now vec.manhattan"),
    ("point3", "point3.distance is now vec.distance3"),
    ("point_adobe", "units.convert(x, \"point\", \"metre\")"),
    ("point_compass", "units.convert(x, \"compass_point\", \"degree\")"),
    ("poise", "units.convert(x, \"poise\", \"pascalsecond\")"),
    ("polar", "polar.to_x is now vec.polar_to_x; polar.to_y is now vec.polar_to_y; polar.to_r is now vec.polar_to_r; polar.to_angle is now vec.polar_to_angle"),
    ("pole", "units.convert(x, \"pole\", \"metre\")"),
    ("polygon", "polygon.interior_angle is now geom.polygon_angle; polygon.area is now geom.polygon_area"),
    ("polygonal", "polygonal.number is now numbers.polygonal"),
    ("poncelet", "units.convert(x, \"poncelet\", \"watt\")"),
    ("pony", "units.convert(x, \"pony\", \"litre\")"),
    ("pood", "units.convert(x, \"pood\", \"kilogram\")"),
    ("porter", "constants.value(\"porter\")"),
    ("pottle", "units.convert(x, \"pottle\", \"litre\")"),
    ("pound", "units.convert(x, \"pound\", \"kilogram\")"),
    ("poundal", "units.convert(x, \"poundal\", \"newton\")"),
    ("poundalft2", "units.convert(x, \"poundalft2\", \"pascal\")"),
    ("poundforce", "units.convert(x, \"poundforce\", \"newton\")"),
    ("poundforcefoot", "units.convert(x, \"poundforcefoot\", \"newtonmetre\")"),
    ("poundforceinch", "units.convert(x, \"poundforceinch\", \"newtonmetre\")"),
    ("poundmole", "units.convert(x, \"poundmole\", \"mole\")"),
    ("poundpercubicfoot", "units.convert(x, \"poundpercubicfoot\", \"kilogrampercubicmetre\")"),
    ("poundpercubicinch", "units.convert(x, \"poundpercubicinch\", \"kilogrampercubicmetre\")"),
    ("poundpergallon_imp", "units.convert(x, \"poundpergallon_imp\", \"kilogrampercubicmetre\")"),
    ("poundpergallon_us", "units.convert(x, \"poundpergallon_us\", \"kilogrampercubicmetre\")"),
    ("pow", "pow.square is now math.square; pow.cube is now math.cube; pow.of is now power(x, y)"),
    ("power", "power.watt_to_hp is now units.convert(x, \"watt\", \"horsepower\"); power.hp_to_watt is now units.convert(x, \"horsepower\", \"watt\")"),
    ("precise", "precise.log1p is now math.log1p; precise.expm1 is now math.expm1"),
    ("pressure", "pressure.pascal_to_bar is now units.convert(x, \"pascal\", \"bar\"); pressure.bar_to_pascal is now units.convert(x, \"bar\", \"pascal\"); pressure.psi_to_bar is now units.convert(x, \"psi\", \"bar\"); pressure.bar_to_psi is now units.convert(x, \"bar\", \"psi\") …"),
    ("prevprime", "prevprime.before is now numbers.prev_prime"),
    ("prime", "prime.next is now numbers.next_prime; prime.nth is now numbers.nth_prime"),
    ("primecount", "primecount.below is now numbers.prime_count"),
    ("primorial", "primorial.of is now numbers.primorial"),
    ("prism", "prism.volume is now geom.prism_volume"),
    ("prob", "prob.and is now stats.prob_and; prob.or is now stats.prob_or; prob.invert is now stats.prob_not"),
    ("prob2", "prob2.binomial_pmf is now stats.binomial_pmf; prob2.poisson_pmf is now stats.poisson_pmf; prob2.normal_cdf is now stats.normal_cdf; prob2.normal_pdf is now stats.normal_pdf"),
    ("profit", "profit.amount is now finance.profit; profit.margin is now finance.profit_margin"),
    ("projectile", "projectile.range is now physics.projectile_range; projectile.max_height is now physics.projectile_max_height; projectile.flight_time is now physics.projectile_flight_time"),
    ("pronic", "pronic.number is now numbers.pronic"),
    ("proportion", "proportion.solve is now math.proportion"),
    ("protonmass", "units.convert(x, \"protonmass\", \"kilogram\")"),
    ("protonmass_const", "constants.value(\"proton_mass\")"),
    ("psi", "units.convert(x, \"psi\", \"pascal\")"),
    ("puncheon", "units.convert(x, \"puncheon\", \"litre\")"),
    ("pyramid", "pyramid.volume is now geom.pyramid_volume"),
    ("quad", "units.convert(x, \"quad\", \"joule\")"),
    ("quadrant", "units.convert(x, \"quadrant\", \"degree\")"),
    ("quadratic", "quadratic.discriminant is now math.discriminant; quadratic.root1 is now math.quadratic_root1; quadratic.root2 is now math.quadratic_root2"),
    ("quake", "quake.energy is now physics.quake_energy"),
    ("quart_imp", "units.convert(x, \"quart_imp\", \"litre\")"),
    ("quart_us", "units.convert(x, \"quart_us\", \"litre\")"),
    ("quarter_mass", "units.convert(x, \"quarter\", \"kilogram\")"),
    ("quartern", "units.convert(x, \"quartern\", \"litre\")"),
    ("quintal", "units.convert(x, \"quintal\", \"kilogram\")"),
    ("quote", "quote.add is now str.quote"),
    ("qword", "units.convert(x, \"qword\", \"byte\")"),
    ("rad_dose", "units.convert(x, \"rad_dose\", \"gray\")"),
    ("radian", "units.convert(x, \"radian\", \"degree\")"),
    ("radianpersecond", "units.convert(x, \"radianpersecond\", \"hertz\")"),
    ("radiation", "radiation.gray_to_rad is now units.convert(x, \"gray\", \"rad_dose\"); radiation.rad_to_gray is now units.convert(x, \"rad_dose\", \"gray\"); radiation.sievert_to_rem is now units.convert(x, \"sievert\", \"rem\"); radiation.rem_to_sievert is now units.convert(x, \"rem\", \"sievert\")"),
    ("ramanujansoldner", "constants.value(\"ramanujan_soldner\")"),
    ("randcolor", "randcolor.hex is now color.random"),
    ("range", "range.contains is now math.in_range"),
    ("readtime", "readtime.minutes is now str.reading_minutes"),
    ("reciprocal", "reciprocal.of is now math.reciprocal"),
    ("rectangle", "rectangle.area is now geom.rect_area; rectangle.perimeter is now geom.rect_perimeter; rectangle.diagonal is now geom.rect_diagonal"),
    ("redshift", "redshift.z is now physics.redshift"),
    ("reducedplanck", "constants.value(\"reduced_planck\")"),
    ("relu", "relu.of is now math.relu"),
    ("rem_dose", "units.convert(x, \"rem\", \"sievert\")"),
    ("resistors", "resistors.series2 is now elec.resistors_series; resistors.parallel2 is now elec.resistors_parallel"),
    ("revbits", "revbits.of is now bits.reverse"),
    ("reyn", "units.convert(x, \"reyn\", \"pascalsecond\")"),
    ("rhombus", "rhombus.area is now geom.rhombus_area"),
    ("ri_japanese", "units.convert(x, \"ri_japanese\", \"metre\")"),
    ("rle", "rle.encode is now encode.rle; rle.decode is now encode.from_rle"),
    ("rod", "units.convert(x, \"rod\", \"metre\")"),
    ("roentgen", "units.convert(x, \"roentgen\", \"coulombperkilogram\")"),
    ("roi", "roi.percent is now finance.roi"),
    ("roman", "roman.to is now numbers.to_roman; roman.from is now numbers.from_roman"),
    ("rood", ""),
    ("rood_area", "units.convert(x, \"rood\", \"squaremetre\")"),
    ("root", "root.square is now math.square_root; root.cube is now math.cbrt; root.nth is now math.nth_root"),
    ("rope", "units.convert(x, \"rope\", \"metre\")"),
    ("rot13", "rot13.apply is now encode.rot13"),
    ("rot47", "rot47.apply is now encode.rot47"),
    ("rot5", "rot5.digits is now encode.rot5"),
    ("rotl", "units.convert(x, \"rotl\", \"kilogram\")"),
    ("rotstr", "rotstr.left is now str.rotate_left; rotstr.right is now str.rotate_right"),
    ("rounding", "rounding.up is now math.round_up; rounding.down is now math.round_down; rounding.half_up is now math.round_half_up; rounding.to_multiple is now math.round_to_multiple"),
    ("rpg", "rpg.damage is now gwgame.damage; rpg.xp_for_level is now gwgame.xp_for_level; rpg.level_from_xp is now gwgame.level_from_xp; rpg.crit is now gwgame.crit …"),
    ("rpm_freq", "units.convert(x, \"rpm\", \"hertz\")"),
    ("rule72", "rule72.years is now finance.rule72"),
    ("rutherford", "units.convert(x, \"rutherford\", \"becquerel\")"),
    ("rydberg_energy", "units.convert(x, \"rydberg_energy\", \"joule\")"),
    ("rydbergconst", "constants.value(\"rydberg\")"),
    ("savings", "savings.future_value is now finance.savings"),
    ("sazhen", "units.convert(x, \"sazhen\", \"metre\")"),
    ("scientific", "scientific.notation is now numbers.scientific"),
    ("screaming", "screaming.of is now str.constant_case"),
    ("screen", "screen.ppi is now geom.ppi"),
    ("scruple", "units.convert(x, \"scruple\", \"kilogram\")"),
    ("sdbm", "sdbm.hash is now hash.sdbm"),
    ("seah", "units.convert(x, \"seah\", \"litre\")"),
    ("season", "season.of is now clock.season"),
    ("section_area", "units.convert(x, \"section\", \"squaremetre\")"),
    ("sector", "sector.area is now geom.sector_area; sector.arc is now geom.sector_arc"),
    ("seer", "units.convert(x, \"seer\", \"kilogram\")"),
    ("sentencecase", "sentencecase.of is now str.sentence_case"),
    ("seq", "seq.triangular is now numbers.triangular; seq.square is now numbers.square_number; seq.cube is now numbers.cube_number; seq.catalan is now numbers.catalan …"),
    ("sextant", "units.convert(x, \"sextant\", \"degree\")"),
    ("sextarius", "units.convert(x, \"sextarius\", \"litre\")"),
    ("shackle", "units.convert(x, \"shackle\", \"metre\")"),
    ("shake", "units.convert(x, \"shake\", \"second\")"),
    ("shaku", "units.convert(x, \"shaku\", \"metre\")"),
    ("shekel", "units.convert(x, \"shekel\", \"kilogram\")"),
    ("sho", "units.convert(x, \"sho\", \"litre\")"),
    ("shortton", "units.convert(x, \"shortton\", \"kilogram\")"),
    ("shot_vol", "units.convert(x, \"shot\", \"litre\")"),
    ("shout", ""),
    ("sidereal_day", "units.convert(x, \"sidereal_day\", \"second\")"),
    ("sidereal_year", "units.convert(x, \"sidereal_year\", \"second\")"),
    ("sierpinski_const", "constants.value(\"sierpinski\")"),
    ("sievert_dose", "units.convert(x, \"sievert\", \"sievert\")"),
    ("sigmoid", "sigmoid.of is now math.sigmoid"),
    ("sign_angle", ""),
    ("silverratio", "constants.value(\"silver_ratio\")"),
    ("sinc", "sinc.of is now math.sinc"),
    ("size", "size.human is now str.human_size"),
    ("slope", "slope.between is now geom.slope"),
    ("slug", "slug.make is now str.slug"),
    ("slugpercubicfoot", "units.convert(x, \"slugpercubicfoot\", \"kilogrampercubicmetre\")"),
    ("smidgen", "units.convert(x, \"smidgen\", \"millilitre\")"),
    ("smoot", ""),
    ("smoothstep", "smoothstep.of is now math.smoothstep"),
    ("softsign", "softsign.of is now math.softsign"),
    ("sol_mars", "units.convert(x, \"sol\", \"second\")"),
    ("solarconstant", "constants.value(\"solar\")"),
    ("solarmass", "units.convert(x, \"solarmass\", \"kilogram\")"),
    ("solarpower", "solarpower.watts is now elec.solar_watts"),
    ("solarradius", "units.convert(x, \"solarradius\", \"metre\")"),
    ("somosquad", "constants.value(\"somos_quadratic\")"),
    ("sound", "sound.add is now music.add_decibels"),
    ("sound2", "sound2.speed is now constants.value(\"speed_of_sound\"); sound2.distance_from_delay is now physics.sound_distance; sound2.time_for_distance is now physics.sound_time"),
    ("soundex", "soundex.of is now str.soundex"),
    ("soundspeedair", "constants.value(\"speed_of_sound\")"),
    ("space", "space.gravity_force is now physics.gravity_force; space.schwarzschild is now physics.schwarzschild; space.orbital_velocity is now physics.orbital_velocity; space.surface_gravity is now physics.surface_gravity"),
    ("span", "units.convert(x, \"span\", \"metre\")"),
    ("special", "special.stirling is now math.stirling; special.logit is now math.logit; special.softplus is now math.softplus; special.gudermannian is now math.gudermannian"),
    ("specificgravity", "specificgravity.of is now physics.specific_gravity"),
    ("speed", "speed.kmh_to_mph is now units.convert(x, \"kmh\", \"mph\"); speed.mph_to_kmh is now units.convert(x, \"mph\", \"kmh\"); speed.mps_to_kmh is now units.convert(x, \"m/s\", \"kmh\"); speed.kmh_to_mps is now units.convert(x, \"kmh\", \"m/s\") …"),
    ("speedoflight_const", "constants.value(\"speed_of_light\")"),
    ("speedoflight_u", ""),
    ("sphere", "sphere.volume is now geom.sphere_volume; sphere.surface is now geom.sphere_surface"),
    ("splitbill", "splitbill.per_person is now finance.split_bill"),
    ("spongebob", ""),
    ("spring", "spring.period is now physics.spring_period; spring.force is now physics.spring_force"),
    ("sqrt2", "constants.value(\"sqrt2\")"),
    ("sqrt3", "constants.value(\"sqrt3\")"),
    ("sqrt5", "constants.value(\"sqrt5\")"),
    ("sqrt7", "constants.value(\"sqrt7\")"),
    ("squarecentimetre", "units.convert(x, \"squarecentimetre\", \"squaremetre\")"),
    ("squarechain", "units.convert(x, \"squarechain\", \"squaremetre\")"),
    ("squaredecimetre", "units.convert(x, \"squaredecimetre\", \"squaremetre\")"),
    ("squarefoot", "units.convert(x, \"squarefoot\", \"squaremetre\")"),
    ("squareinch", "units.convert(x, \"squareinch\", \"squaremetre\")"),
    ("squarekilometre", "units.convert(x, \"squarekilometre\", \"squaremetre\")"),
    ("squarelink", "units.convert(x, \"squarelink\", \"squaremetre\")"),
    ("squaremetre", "units.convert(x, \"squaremetre\", \"squaremetre\")"),
    ("squaremile", "units.convert(x, \"squaremile\", \"squaremetre\")"),
    ("squaremillimetre", "units.convert(x, \"squaremillimetre\", \"squaremetre\")"),
    ("squarenauticalmile", "units.convert(x, \"squarenauticalmile\", \"squaremetre\")"),
    ("squareperch", "units.convert(x, \"squareperch\", \"squaremetre\")"),
    ("squarerod", "units.convert(x, \"squarerod\", \"squaremetre\")"),
    ("squareyard", "units.convert(x, \"squareyard\", \"squaremetre\")"),
    ("stadium", "units.convert(x, \"stadium\", \"metre\")"),
    ("standardgravity", "units.convert(x, \"standardgravity\", \"metrepersecondsquared\")"),
    ("standardgravity_const", "constants.value(\"standard_gravity\")"),
    ("star", "star.number is now numbers.star"),
    ("statcoulomb", "units.convert(x, \"statcoulomb\", \"coulomb\")"),
    ("stats2", "stats2.coefficient_variation is now stats.coefficient_variation; stats2.standard_error is now stats.standard_error; stats2.margin_error is now stats.margin_error"),
    ("stefanboltzmann", "constants.value(\"stefan_boltzmann\")"),
    ("step", "step.at is now math.step"),
    ("stere", "units.convert(x, \"stere\", \"litre\")"),
    ("sthene", "units.convert(x, \"sthene\", \"newton\")"),
    ("stokes", "units.convert(x, \"stokes\", \"squaremetrepersecond\")"),
    ("stone", "stone.stone_to_kg is now units.convert(x, \"stone\", \"kilogram\"); stone.kg_to_stone is now units.convert(x, \"kilogram\", \"stone\")"),
    ("storage", "storage.bytes_to_kb is now units.convert(x, \"byte\", \"kibibyte\"); storage.kb_to_mb is now units.convert(x, \"kibibyte\", \"mebibyte\"); storage.mb_to_gb is now units.convert(x, \"mebibyte\", \"gibibyte\"); storage.gb_to_tb is now units.convert(x, \"gibibyte\", \"tebibyte\") …"),
    ("strip", "strip.prefix is now str.strip_prefix; strip.suffix is now str.strip_suffix"),
    ("sun_japanese", "units.convert(x, \"sun_japanese\", \"metre\")"),
    ("supergolden", "constants.value(\"supergolden_ratio\")"),
    ("swapcase", "swapcase.apply is now str.swap_case"),
    ("syllables", "syllables.count is now str.syllables"),
    ("tablespoon_us", "units.convert(x, \"tablespoon_us\", \"litre\")"),
    ("tael", "units.convert(x, \"tael\", \"kilogram\")"),
    ("talent", "units.convert(x, \"talent\", \"kilogram\")"),
    ("tau_const", "constants.value(\"tau\")"),
    ("tax", "tax.add is now finance.add_tax; tax.remove is now finance.remove_tax"),
    ("tdee", "tdee.from_bmr is now health.tdee"),
    ("teacup_cook", "units.convert(x, \"teacup\", \"millilitre\")"),
    ("teaspoon_us", "units.convert(x, \"teaspoon_us\", \"litre\")"),
    ("tebibyte", "units.convert(x, \"tebibyte\", \"byte\")"),
    ("technicalatmosphere", "units.convert(x, \"technicalatmosphere\", \"pascal\")"),
    ("temp", "temp.c_to_f is now units.convert(x, \"celsius\", \"fahrenheit\"); temp.f_to_c is now units.convert(x, \"fahrenheit\", \"celsius\"); temp.c_to_k is now units.convert(x, \"celsius\", \"kelvin\"); temp.k_to_c is now units.convert(x, \"kelvin\", \"celsius\")"),
    ("temp2", "temp2.c_to_rankine is now units.convert(x, \"celsius\", \"rankine\"); temp2.rankine_to_c is now units.convert(x, \"rankine\", \"celsius\"); temp2.f_to_rankine is now units.convert(x, \"fahrenheit\", \"rankine\"); temp2.rankine_to_f is now units.convert(x, \"rankine\", \"fahrenheit\") …"),
    ("tempo", "tempo.bpm_to_ms is now music.bpm_to_ms; tempo.ms_to_bpm is now music.ms_to_bpm"),
    ("terabyte", "units.convert(x, \"terabyte\", \"byte\")"),
    ("terahertz", "units.convert(x, \"terahertz\", \"hertz\")"),
    ("terametre", "units.convert(x, \"terametre\", \"metre\")"),
    ("tetrahedron", "tetrahedron.volume is now geom.tetrahedron_volume; tetrahedron.surface is now geom.tetrahedron_surface"),
    ("therm", "units.convert(x, \"therm\", \"joule\")"),
    ("thermo", "thermo.energy is now physics.heat_energy"),
    ("thou", "units.convert(x, \"thou\", \"metre\")"),
    ("timeof", "timeof.hours_to_seconds is now units.convert(x, \"hour\", \"second\"); timeof.seconds_to_hours is now units.convert(x, \"second\", \"hour\"); timeof.days_to_seconds is now units.convert(x, \"day\", \"second\"); timeof.seconds_to_days is now units.convert(x, \"second\", \"day\")"),
    ("tip", "tip.amount is now finance.tip; tip.total is now finance.tip_total"),
    ("to_japanese", "units.convert(x, \"to_japanese\", \"litre\")"),
    ("tod", "units.convert(x, \"tod\", \"kilogram\")"),
    ("toise", "units.convert(x, \"toise\", \"metre\")"),
    ("token", "token.hex is now pick.token"),
    ("tola", "units.convert(x, \"tola\", \"kilogram\")"),
    ("tonne", "units.convert(x, \"tonne\", \"kilogram\")"),
    ("tonneforce", "units.convert(x, \"tonneforce\", \"newton\")"),
    ("tonnepercubicmetre", "units.convert(x, \"tonnepercubicmetre\", \"kilogrampercubicmetre\")"),
    ("tonrefrigeration", "units.convert(x, \"tonrefrigeration\", \"watt\")"),
    ("tontnt", "units.convert(x, \"tontnt\", \"joule\")"),
    ("torque", "torque.nm_to_lbft is now units.convert(x, \"newtonmetre\", \"poundforcefoot\"); torque.lbft_to_nm is now units.convert(x, \"poundforcefoot\", \"newtonmetre\")"),
    ("torr", "units.convert(x, \"torr\", \"pascal\")"),
    ("torus", "torus.volume is now geom.torus_volume"),
    ("totient", "totient.of is now numbers.totient"),
    ("township", "units.convert(x, \"township\", \"squaremetre\")"),
    ("transform", "transform.rotate_x is now vec.rotate_x; transform.rotate_y is now vec.rotate_y"),
    ("trapezoid", "trapezoid.area is now geom.trapezoid_area"),
    ("triangle", "triangle.hypotenuse is now geom.hypotenuse; triangle.heron is now geom.triangle_heron; triangle.is_right is now geom.is_right_triangle"),
    ("tribonacci", "tribonacci.number is now numbers.tribonacci"),
    ("tribonacciconstant", "constants.value(\"tribonacci\")"),
    ("trig2", "trig2.haversin is now math.haversin; trig2.versin is now math.versin; trig2.coversin is now math.coversin; trig2.exsec is now math.exsec …"),
    ("trigx", "trigx.sec is now math.sec; trigx.csc is now math.csc; trigx.cot is now math.cot"),
    ("troyounce", "units.convert(x, \"troyounce\", \"kilogram\")"),
    ("troypound", "units.convert(x, \"troypound\", \"kilogram\")"),
    ("truncate", "truncate.to is now str.truncate; truncate.words is now str.truncate_words"),
    ("tun", "units.convert(x, \"tun\", \"litre\")"),
    ("turn", "turn.to_deg is now units.convert(x, \"turn\", \"degree\"); turn.from_deg is now units.convert(x, \"degree\", \"turn\"); turn.to_rad is now units.convert(x, \"turn\", \"radian\"); turn.from_rad is now units.convert(x, \"radian\", \"turn\")"),
    ("turn_angle", "units.convert(x, \"turn\", \"degree\")"),
    ("twinprime", "constants.value(\"twin_prime\")"),
    ("twip", "units.convert(x, \"twip\", \"metre\")"),
    ("typographicpoint", ""),
    ("typography", "typography.pt_to_mm is now units.convert(x, \"point\", \"millimetre\"); typography.mm_to_pt is now units.convert(x, \"millimetre\", \"point\"); typography.pt_to_inch is now units.convert(x, \"point\", \"inch\"); typography.inch_to_pt is now units.convert(x, \"inch\", \"point\")"),
    ("uncia_roman", "units.convert(x, \"uncia_roman\", \"kilogram\")"),
    ("universalparabolic", "constants.value(\"universal_parabolic\")"),
    ("url", "url.encode is now encode.url; url.decode is now encode.from_url"),
    ("urna", "units.convert(x, \"urna\", \"litre\")"),
    ("uuid", "uuid.make is now pick.uuid"),
    ("vacuumpermeability", "constants.value(\"vacuum_permeability\")"),
    ("vacuumpermittivity", "constants.value(\"vacuum_permittivity\")"),
    ("vara", "units.convert(x, \"vara\", \"metre\")"),
    ("vec2", "vec2.length is now vec.length; vec2.dot is now vec.dot; vec2.angle is now vec.angle"),
    ("vec3", "vec3.length is now vec.length3; vec3.dot is now vec.dot3"),
    ("vershok", "units.convert(x, \"vershok\", \"metre\")"),
    ("verst", "units.convert(x, \"verst\", \"metre\")"),
    ("vigenere", "vigenere.encode is now encode.vigenere; vigenere.decode is now encode.from_vigenere"),
    ("virgate", "units.convert(x, \"virgate\", \"squaremetre\")"),
    ("viswanath", "constants.value(\"viswanath\")"),
    ("voltampere", "units.convert(x, \"voltampere\", \"watt\")"),
    ("volume", "volume.liter_to_gallon is now units.convert(x, \"litre\", \"gallon_us\"); volume.gallon_to_liter is now units.convert(x, \"gallon_us\", \"litre\"); volume.liter_to_ml is now units.convert(x, \"litre\", \"millilitre\"); volume.ml_to_liter is now units.convert(x, \"millilitre\", \"litre\") …"),
    ("vonklitzing", "constants.value(\"von_klitzing\")"),
    ("wa_thai", "units.convert(x, \"wa_thai\", \"metre\")"),
    ("wage", "wage.weekly is now finance.weekly_wage; wage.overtime is now finance.overtime_wage"),
    ("wallis_const", "constants.value(\"wallis\")"),
    ("watch_time", "units.convert(x, \"watch\", \"second\")"),
    ("water", "water.daily is now health.daily_water"),
    ("watthour", "units.convert(x, \"watthour\", \"joule\")"),
    ("wave", "wave.frequency is now physics.wave_frequency; wave.wavelength is now physics.wavelength; wave.period is now physics.wave_period"),
    ("wave2", "wave2.angular is now physics.angular_frequency; wave2.period is now physics.period; wave2.frequency is now physics.frequency"),
    ("weber_mag", "units.convert(x, \"weber\", \"weber\")"),
    ("weburl", "weburl.valid is now valid.url"),
    ("week", "units.convert(x, \"week\", \"second\")"),
    ("weekday", "weekday.of is now clock.weekday"),
    ("weight", "weight.kg_to_lb is now units.convert(x, \"kilogram\", \"pound\"); weight.lb_to_kg is now units.convert(x, \"pound\", \"kilogram\")"),
    ("wey", "units.convert(x, \"wey\", \"kilogram\")"),
    ("wienconstant", "constants.value(\"wien\")"),
    ("wind", "wind.chill is now weather.wind_chill"),
    ("wineglass_cook", "units.convert(x, \"wineglass\", \"millilitre\")"),
    ("word16", "units.convert(x, \"word16\", \"byte\")"),
    ("words", "words.reverse is now str.reverse_words; words.first is now str.first_word; words.last is now str.last_word"),
    ("work", "work.joules is now physics.work"),
    ("wrap", "wrap.at is now str.wrap"),
    ("wrapv", "wrapv.into is now math.wrap"),
    ("xunit", "units.convert(x, \"xunit\", \"metre\")"),
    ("yard", "units.convert(x, \"yard\", \"metre\")"),
    ("yardpersecond", "units.convert(x, \"yardpersecond\", \"metrepersecond\")"),
    ("year_common", "units.convert(x, \"year_common\", \"second\")"),
    ("year_julian", "units.convert(x, \"year\", \"second\")"),
    ("yesno", "yesno.of is now str.yes_no"),
    ("zfill", "zfill.of is now str.zfill"),
    ("zhang", "units.convert(x, \"zhang\", \"metre\")"),
    ("zodiac", ""),
    ("zolotnik", "units.convert(x, \"zolotnik\", \"kilogram\")"),
    ("zscore", "zscore.of is now stats.zscore"),
];

/// What became of a function of the old standard library.
pub fn moved_function(name: &str) -> Option<&'static str> {
    MOVED_FUNCTIONS.iter().find(|(old, _)| *old == name).map(|(_, new)| *new)
}

/// What became of a module of the old standard library.
pub fn moved_module(name: &str) -> Option<&'static str> {
    MOVED_MODULES.iter().find(|(old, _)| *old == name).map(|(_, new)| *new)
}

pub fn is_builtin_module(name: &str) -> bool {
    BUILTIN_MODULES.contains(&name)
}

/// Why a call does not fit a built-in's signature.
pub enum CheckError {
    /// the built-in takes this many values
    Arity(usize),
    /// argument `index` (0-based) should have this type
    Arg { index: usize, expected: Type },
    /// any other rule, as a complete message
    Other(String),
}

/// A call that fits: how to convert each argument (int → float), and the result type.
pub struct Checked {
    pub convert: Vec<Option<BaseType>>,
    pub ret: Type,
}

impl Builtin {
    fn entry(self) -> &'static (Builtin, &'static str, Sig) {
        TABLE.iter().find(|(b, _, _)| *b == self).expect("every builtin is in the table")
    }

    pub fn name(self) -> &'static str {
        self.entry().1
    }

    /// Functions return a value and are used in expressions; procedures are statements.
    /// A pylib call: Python may print, so Globw's own output is flushed first.
    pub fn is_pylib(self) -> bool {
        use Builtin::*;
        matches!(
            self,
            PyVersion | PyModule | PyEval | PyRun | PyGet | PySet | PyShare | PyCall | PyMethod | PyCallWith | PyMethodWith
                | PyValue | PyItem | PyLen | PyIsNone | PyToInt | PyToReal | PyToText | PyToBool | PyToInts | PyToReals
                | PyToTexts | PyToNungw | PyFree | PyPathCall | PyPathGet | PyPathCallNamed | PyCallNamed
                | PyMethodNamed
        )
    }

    pub fn is_function(self) -> bool {
        match self.entry().2 {
            Sig::Fixed(_, ret) => ret.is_some(),
            Sig::Flexible { function } => function,
        }
    }

    /// Checks the argument types of a call.
    pub fn check(self, args: &[Type]) -> Result<Checked, CheckError> {
        match &self.entry().2 {
            Sig::Fixed(params, ret) => {
                if args.len() != params.len() {
                    return Err(CheckError::Arity(params.len()));
                }
                for (index, (&a, &p)) in args.iter().zip(params.iter()).enumerate() {
                    let fits = match a {
                        Type::Unknown => true,
                        Type::Base(x) => join(p, x) == Some(p),
                        _ => false,
                    };
                    if !fits {
                        return Err(CheckError::Arg { index, expected: Type::Base(p) });
                    }
                }
                Ok(Checked {
                    convert: params.iter().map(|&p| Some(p)).collect(),
                    ret: ret.map_or(Type::Unknown, Type::Base),
                })
            }
            Sig::Flexible { .. } => library::check(self, args),
        }
    }

    pub fn id(self) -> u16 {
        TABLE.iter().position(|(b, _, _)| *b == self).expect("every builtin is in the table") as u16
    }

    pub fn from_id(id: u16) -> Builtin {
        TABLE[id as usize].0
    }
}

pub fn lookup(name: &str) -> Option<Builtin> {
    TABLE.iter().find(|(_, n, _)| *n == name).map(|(b, _, _)| *b)
}

/// A JSON catalogue of every builtin -- its name and a readable signature -- for
/// editor tooling (completion and hover). Fixed signatures are rendered exactly
/// (`(int, string) -> float`); flexible ones show `(...)`. Names are made of
/// letters, digits, `.` and `_`, so no JSON escaping is needed.
pub fn catalogue_json() -> String {
    fn type_name(b: &BaseType) -> &'static str {
        match b {
            BaseType::Int => "int",
            BaseType::Real => "float",
            BaseType::Str => "string",
            BaseType::Bool => "bool",
        }
    }
    let mut out = String::from("[");
    // internal names (pylib.__call) are not offered to editors
    for (i, (_b, name, sig)) in TABLE.iter().filter(|(_, n, _)| !n.contains(".__")).enumerate() {
        if i > 0 {
            out.push(',');
        }
        let rendered = match sig {
            Sig::Fixed(params, ret) => {
                let ps: Vec<&str> = params.iter().map(type_name).collect();
                let tail = ret.map(|r| format!(" -> {}", type_name(&r))).unwrap_or_default();
                format!("({}){}", ps.join(", "), tail)
            }
            Sig::Flexible { function } => {
                if *function {
                    "(...) -> value".to_string()
                } else {
                    "(...)".to_string()
                }
            }
        };
        out.push_str(&format!("{{\"name\":\"{}\",\"sig\":\"{}\"}}", name, rendered));
    }
    out.push(']');
    out
}

pub(crate) const NO_WINDOW: &str = "there is no window: call window(...) first";

fn int(v: &Value) -> i64 {
    match v {
        Value::Int(n) => *n,
        other => panic!("internal error: expected an int, found {:?}", other),
    }
}

fn real(v: &Value) -> f64 {
    match v {
        Value::Real(r) => *r,
        other => panic!("internal error: expected a float, found {:?}", other),
    }
}

fn text(v: &Value) -> &str {
    match v {
        Value::Str(s) => s,
        other => panic!("internal error: expected a string, found {:?}", other),
    }
}

/// Draw a named vector icon inside the box (x, y)..(x+s, y+s). Used by the `gtq` icon helpers.
fn draw_icon(c: &mut crate::canvas::Canvas, name: &str, x: f64, y: f64, s: f64, col: u32) {
    let l = |c: &mut crate::canvas::Canvas, x1: f64, y1: f64, x2: f64, y2: f64| {
        c.line(x + x1 * s, y + y1 * s, x + x2 * s, y + y2 * s, col);
    };
    let ci = |c: &mut crate::canvas::Canvas, cx: f64, cy: f64, r: f64| {
        c.circle(x + cx * s, y + cy * s, r * s, col);
    };
    let ring = |c: &mut crate::canvas::Canvas, cx: f64, cy: f64, r: f64| {
        let n = 36;
        let (ox, oy) = (x + cx * s, y + cy * s);
        let rr = r * s;
        let mut prev = (ox + rr, oy);
        for k in 1..=n {
            let a = k as f64 / n as f64 * std::f64::consts::TAU;
            let p = (ox + rr * a.cos(), oy + rr * a.sin());
            c.line(prev.0, prev.1, p.0, p.1, col);
            prev = p;
        }
    };
    let rc = |c: &mut crate::canvas::Canvas, x1: f64, y1: f64, x2: f64, y2: f64| {
        c.rect(x + x1 * s, y + y1 * s, (x2 - x1) * s, (y2 - y1) * s, col);
    };
    match name {
        "check" => {
            l(c, 0.2, 0.55, 0.42, 0.78);
            l(c, 0.42, 0.78, 0.82, 0.25);
        }
        "close" => {
            l(c, 0.22, 0.22, 0.78, 0.78);
            l(c, 0.78, 0.22, 0.22, 0.78);
        }
        "plus" => {
            l(c, 0.5, 0.18, 0.5, 0.82);
            l(c, 0.18, 0.5, 0.82, 0.5);
        }
        "minus" => l(c, 0.18, 0.5, 0.82, 0.5),
        "up" => {
            l(c, 0.5, 0.82, 0.5, 0.22);
            l(c, 0.5, 0.22, 0.3, 0.44);
            l(c, 0.5, 0.22, 0.7, 0.44);
        }
        "down" => {
            l(c, 0.5, 0.18, 0.5, 0.78);
            l(c, 0.5, 0.78, 0.3, 0.56);
            l(c, 0.5, 0.78, 0.7, 0.56);
        }
        "left" => {
            l(c, 0.82, 0.5, 0.22, 0.5);
            l(c, 0.22, 0.5, 0.44, 0.3);
            l(c, 0.22, 0.5, 0.44, 0.7);
        }
        "right" => {
            l(c, 0.18, 0.5, 0.78, 0.5);
            l(c, 0.78, 0.5, 0.56, 0.3);
            l(c, 0.78, 0.5, 0.56, 0.7);
        }
        "chevron_up" => {
            l(c, 0.25, 0.6, 0.5, 0.35);
            l(c, 0.5, 0.35, 0.75, 0.6);
        }
        "chevron_down" => {
            l(c, 0.25, 0.4, 0.5, 0.65);
            l(c, 0.5, 0.65, 0.75, 0.4);
        }
        "chevron_left" => {
            l(c, 0.6, 0.25, 0.35, 0.5);
            l(c, 0.35, 0.5, 0.6, 0.75);
        }
        "chevron_right" => {
            l(c, 0.4, 0.25, 0.65, 0.5);
            l(c, 0.65, 0.5, 0.4, 0.75);
        }
        "menu" => {
            l(c, 0.2, 0.3, 0.8, 0.3);
            l(c, 0.2, 0.5, 0.8, 0.5);
            l(c, 0.2, 0.7, 0.8, 0.7);
        }
        "kebab" => {
            ci(c, 0.5, 0.25, 0.06);
            ci(c, 0.5, 0.5, 0.06);
            ci(c, 0.5, 0.75, 0.06);
        }
        "gear" => {
            ring(c, 0.5, 0.5, 0.3);
            ring(c, 0.5, 0.5, 0.12);
            l(c, 0.5, 0.1, 0.5, 0.25);
            l(c, 0.5, 0.75, 0.5, 0.9);
            l(c, 0.1, 0.5, 0.25, 0.5);
            l(c, 0.75, 0.5, 0.9, 0.5);
        }
        "home" => {
            l(c, 0.18, 0.5, 0.5, 0.2);
            l(c, 0.5, 0.2, 0.82, 0.5);
            rc(c, 0.3, 0.5, 0.7, 0.8);
        }
        "search" => {
            ring(c, 0.42, 0.42, 0.22);
            l(c, 0.58, 0.58, 0.82, 0.82);
        }
        "heart" => {
            ci(c, 0.34, 0.38, 0.16);
            ci(c, 0.66, 0.38, 0.16);
            l(c, 0.2, 0.46, 0.5, 0.82);
            l(c, 0.8, 0.46, 0.5, 0.82);
        }
        "star" => {
            let (cx, cy, ro, ri) = (x + 0.5 * s, y + 0.52 * s, 0.4 * s, 0.17 * s);
            let mut pts = [(0.0, 0.0); 10];
            for (k, p) in pts.iter_mut().enumerate() {
                let ang = -std::f64::consts::FRAC_PI_2 + k as f64 * std::f64::consts::PI / 5.0;
                let r = if k % 2 == 0 { ro } else { ri };
                *p = (cx + r * ang.cos(), cy + r * ang.sin());
            }
            for k in 0..10 {
                let (a, b) = (pts[k], pts[(k + 1) % 10]);
                c.line(a.0, a.1, b.0, b.1, col);
            }
        }
        "user" => {
            ci(c, 0.5, 0.35, 0.16);
            l(c, 0.25, 0.82, 0.34, 0.62);
            l(c, 0.34, 0.62, 0.66, 0.62);
            l(c, 0.66, 0.62, 0.75, 0.82);
        }
        "bell" => {
            ring(c, 0.5, 0.42, 0.22);
            l(c, 0.28, 0.6, 0.72, 0.6);
            ci(c, 0.5, 0.72, 0.05);
        }
        "mail" => {
            rc(c, 0.2, 0.3, 0.8, 0.7);
            l(c, 0.2, 0.3, 0.5, 0.52);
            l(c, 0.5, 0.52, 0.8, 0.3);
        }
        "trash" => {
            l(c, 0.25, 0.3, 0.75, 0.3);
            l(c, 0.4, 0.3, 0.42, 0.22);
            l(c, 0.42, 0.22, 0.58, 0.22);
            l(c, 0.58, 0.22, 0.6, 0.3);
            rc(c, 0.3, 0.3, 0.7, 0.8);
        }
        "pencil" => {
            l(c, 0.25, 0.78, 0.68, 0.32);
            l(c, 0.68, 0.32, 0.78, 0.42);
            l(c, 0.78, 0.42, 0.35, 0.88);
            l(c, 0.25, 0.78, 0.22, 0.88);
        }
        "save" => {
            rc(c, 0.22, 0.22, 0.78, 0.78);
            rc(c, 0.35, 0.22, 0.65, 0.42);
            rc(c, 0.32, 0.55, 0.68, 0.78);
        }
        "folder" => {
            rc(c, 0.2, 0.35, 0.8, 0.75);
            l(c, 0.2, 0.35, 0.34, 0.28);
            l(c, 0.34, 0.28, 0.48, 0.35);
        }
        "file" => {
            rc(c, 0.3, 0.2, 0.7, 0.8);
            l(c, 0.58, 0.2, 0.58, 0.32);
            l(c, 0.58, 0.32, 0.7, 0.32);
        }
        "play" => {
            l(c, 0.32, 0.25, 0.32, 0.75);
            l(c, 0.32, 0.25, 0.78, 0.5);
            l(c, 0.32, 0.75, 0.78, 0.5);
        }
        "pause" => {
            rc(c, 0.32, 0.25, 0.44, 0.75);
            rc(c, 0.56, 0.25, 0.68, 0.75);
        }
        "stop" => rc(c, 0.3, 0.3, 0.7, 0.7),
        "next" => {
            l(c, 0.28, 0.25, 0.28, 0.75);
            l(c, 0.28, 0.25, 0.62, 0.5);
            l(c, 0.28, 0.75, 0.62, 0.5);
            l(c, 0.68, 0.25, 0.68, 0.75);
        }
        "prev" => {
            l(c, 0.72, 0.25, 0.72, 0.75);
            l(c, 0.72, 0.25, 0.38, 0.5);
            l(c, 0.72, 0.75, 0.38, 0.5);
            l(c, 0.32, 0.25, 0.32, 0.75);
        }
        "volume" => {
            rc(c, 0.2, 0.42, 0.35, 0.58);
            l(c, 0.35, 0.5, 0.55, 0.3);
            l(c, 0.55, 0.3, 0.55, 0.7);
            l(c, 0.35, 0.5, 0.55, 0.7);
            l(c, 0.64, 0.4, 0.72, 0.5);
            l(c, 0.72, 0.5, 0.64, 0.6);
        }
        "mute" => {
            rc(c, 0.2, 0.42, 0.35, 0.58);
            l(c, 0.35, 0.5, 0.55, 0.3);
            l(c, 0.55, 0.3, 0.55, 0.7);
            l(c, 0.35, 0.5, 0.55, 0.7);
            l(c, 0.62, 0.4, 0.8, 0.6);
            l(c, 0.8, 0.4, 0.62, 0.6);
        }
        "wifi" => {
            ci(c, 0.5, 0.78, 0.05);
            ring(c, 0.5, 0.78, 0.22);
            ring(c, 0.5, 0.78, 0.38);
        }
        "battery" => {
            rc(c, 0.2, 0.38, 0.75, 0.62);
            rc(c, 0.75, 0.45, 0.8, 0.55);
            rc(c, 0.24, 0.42, 0.5, 0.58);
        }
        "lock" => {
            rc(c, 0.3, 0.5, 0.7, 0.8);
            ring(c, 0.5, 0.42, 0.14);
            l(c, 0.36, 0.42, 0.36, 0.5);
            l(c, 0.64, 0.42, 0.64, 0.5);
        }
        "unlock" => {
            rc(c, 0.3, 0.5, 0.7, 0.8);
            ring(c, 0.38, 0.42, 0.14);
            l(c, 0.52, 0.4, 0.52, 0.5);
        }
        "eye" => {
            l(c, 0.2, 0.5, 0.5, 0.32);
            l(c, 0.5, 0.32, 0.8, 0.5);
            l(c, 0.2, 0.5, 0.5, 0.68);
            l(c, 0.5, 0.68, 0.8, 0.5);
            ci(c, 0.5, 0.5, 0.1);
        }
        "eye_off" => {
            l(c, 0.2, 0.5, 0.5, 0.32);
            l(c, 0.5, 0.32, 0.8, 0.5);
            l(c, 0.2, 0.5, 0.5, 0.68);
            l(c, 0.5, 0.68, 0.8, 0.5);
            ci(c, 0.5, 0.5, 0.1);
            l(c, 0.2, 0.8, 0.8, 0.2);
        }
        "calendar" => {
            rc(c, 0.2, 0.28, 0.8, 0.78);
            l(c, 0.2, 0.42, 0.8, 0.42);
            l(c, 0.35, 0.28, 0.35, 0.2);
            l(c, 0.65, 0.28, 0.65, 0.2);
        }
        "clock" => {
            ring(c, 0.5, 0.5, 0.3);
            l(c, 0.5, 0.5, 0.5, 0.3);
            l(c, 0.5, 0.5, 0.64, 0.5);
        }
        "pin" => {
            ci(c, 0.5, 0.4, 0.18);
            l(c, 0.36, 0.5, 0.5, 0.82);
            l(c, 0.64, 0.5, 0.5, 0.82);
        }
        "tag" => {
            l(c, 0.25, 0.3, 0.6, 0.3);
            l(c, 0.6, 0.3, 0.8, 0.5);
            l(c, 0.8, 0.5, 0.6, 0.7);
            l(c, 0.6, 0.7, 0.25, 0.7);
            l(c, 0.25, 0.7, 0.25, 0.3);
            ci(c, 0.37, 0.44, 0.05);
        }
        "flag" => {
            l(c, 0.3, 0.2, 0.3, 0.8);
            rc(c, 0.3, 0.24, 0.66, 0.46);
        }
        "bookmark" => {
            l(c, 0.32, 0.2, 0.32, 0.8);
            l(c, 0.32, 0.8, 0.5, 0.62);
            l(c, 0.5, 0.62, 0.68, 0.8);
            l(c, 0.68, 0.8, 0.68, 0.2);
            l(c, 0.32, 0.2, 0.68, 0.2);
        }
        "download" => {
            l(c, 0.5, 0.22, 0.5, 0.62);
            l(c, 0.35, 0.48, 0.5, 0.64);
            l(c, 0.65, 0.48, 0.5, 0.64);
            l(c, 0.28, 0.78, 0.72, 0.78);
        }
        "upload" => {
            l(c, 0.5, 0.64, 0.5, 0.24);
            l(c, 0.35, 0.4, 0.5, 0.24);
            l(c, 0.65, 0.4, 0.5, 0.24);
            l(c, 0.28, 0.78, 0.72, 0.78);
        }
        "refresh" => {
            ring(c, 0.5, 0.5, 0.28);
            l(c, 0.78, 0.5, 0.68, 0.38);
            l(c, 0.78, 0.5, 0.88, 0.38);
        }
        _ => ci(c, 0.5, 0.5, 0.3),
    }
}

/// Run-time state of the built-ins: the window, the clock and the random generator.
pub struct Env {
    pub(crate) graphics: Option<Graphics>,
    pub(crate) fonts: Fonts,
    start: Instant,
    rng: u64,
    /// the mouse button state at the previous frame, for `gtq` click detection
    pub(crate) prev_down: bool,
    /// focus, text editing and theme of the interactive `gtq` widgets
    pub(crate) gui: crate::gui::GuiState,
    /// the windows that are not the current one, by number - 1 (the current
    /// one's slot is empty: it lives in `graphics`, `gui` and `prev_down`)
    pub(crate) windows: Vec<Option<crate::gui::WindowSlot>>,
    /// the number - 1 of the current window
    pub(crate) current: usize,
    /// the 3D models, by number - 1 (model.load, model.new)
    models: Vec<crate::model3d::Model>,
    /// false after gpu3d(false): the 3D stays in software in every window
    gpu3d_wanted: bool,
}

impl Default for Env {
    fn default() -> Env {
        let seed = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0x9E37_79B9, |d| d.as_nanos() as u64);
        Env {
            graphics: None,
            fonts: Fonts::default(),
            start: Instant::now(),
            rng: seed | 1,
            prev_down: false,
            gui: crate::gui::GuiState::default(),
            windows: Vec::new(),
            current: 0,
            models: Vec::new(),
            gpu3d_wanted: true,
        }
    }
}

impl Env {
    fn next_random(&mut self) -> u64 {
        // xorshift64
        let mut x = self.rng;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.rng = x;
        x
    }

    fn window(&mut self) -> Result<&mut Graphics, String> {
        self.graphics.as_mut().ok_or_else(|| NO_WINDOW.to_string())
    }

    /// The model with this number (as model.load or model.new gave it).
    fn model(&mut self, id: i64, who: &str) -> Result<&mut crate::model3d::Model, String> {
        let n = self.models.len();
        usize::try_from(id - 1)
            .ok()
            .and_then(|i| self.models.get_mut(i))
            .ok_or_else(|| match n {
                0 => format!("{}: {} is not a model: no model was loaded yet (use model.load or model.new)", who, id),
                _ => format!("{}: {} is not a model: the models are numbered 1 to {}", who, id, n),
            })
    }

    /// Sends the 3D of every open window to the GPU or keeps it in software.
    pub(crate) fn set_gpu3d(&mut self, on: bool) {
        self.gpu3d_wanted = on;
        let on = on && crate::render3d::gpu_ready();
        let set = |g: &mut Graphics| {
            if g.is_headless() {
                return;
            }
            g.canvas.sync();
            g.canvas.gpu3d = on;
            g.canvas.depth_reset = true;
        };
        if let Some(g) = self.graphics.as_mut() {
            set(g);
        }
        for slot in self.windows.iter_mut().flatten() {
            set(&mut slot.graphics);
        }
    }

    /// True unless the program asked for software 3D (new windows follow it).
    pub(crate) fn gpu3d_wanted(&self) -> bool {
        self.gpu3d_wanted
    }

    /// Runs a built-in; procedures return `Value::Null`.
    pub fn call(&mut self, b: Builtin, args: &[Value]) -> Result<Value, String> {
        // a compact array reaches a built-in as a list, and what the built-in
        // changes in it (a sort, a shuffle...) is taken back
        if args.iter().any(|a| matches!(a, Value::Packed(_))) {
            let lists: Vec<Value> = args
                .iter()
                .map(|a| match a {
                    Value::Packed(p) => Value::Seq(std::rc::Rc::new(std::cell::RefCell::new(p.borrow().values()))),
                    other => other.clone(),
                })
                .collect();
            let result = self.call(b, &lists);
            for (a, l) in args.iter().zip(&lists) {
                if let (Value::Packed(p), Value::Seq(q)) = (a, l) {
                    p.borrow_mut().take(&q.borrow());
                }
            }
            return result;
        }
        // the permissions (--allow-...) of every built-in, here or in the library
        #[cfg(feature = "native")]
        library::cap_check(b, args)?;
        Ok(match b {
            Rgb => {
                let c = |v: &Value| int(v).clamp(0, 255);
                Value::Str(format!("#{:02x}{:02x}{:02x}", c(&args[0]), c(&args[1]), c(&args[2])).into())
            }
            Random => match args {
                [] => Value::Real((self.next_random() >> 11) as f64 / (1u64 << 53) as f64),
                [Value::Int(lo), Value::Int(hi)] => {
                    let (lo, hi) = (*lo, *hi);
                    if lo > hi {
                        return Err(format!("random: the minimum ({}) is greater than the maximum ({})", lo, hi));
                    }
                    let span = (hi as i128 - lo as i128 + 1) as u128;
                    Value::Int((lo as i128 + (self.next_random() as u128 % span) as i128) as i64)
                }
                _ => {
                    // a float in [min, max)
                    let (lo, hi) = (real(&args[0]), real(&args[1]));
                    if lo > hi {
                        return Err(format!(
                            "random: the minimum ({}) is greater than the maximum ({})",
                            crate::vm::format_real(lo),
                            crate::vm::format_real(hi)
                        ));
                    }
                    if !(lo.is_finite() && hi.is_finite()) {
                        return Err("random: the minimum and the maximum must be finite numbers".to_string());
                    }
                    let u = (self.next_random() >> 11) as f64 / (1u64 << 53) as f64;
                    let x = lo + u * (hi - lo);
                    Value::Real(if x >= hi && hi > lo { lo.max(hi - (hi - lo) * f64::EPSILON) } else { x })
                }
            },
            Time => Value::Real(self.start.elapsed().as_secs_f64()),
            Sin => Value::Real(real(&args[0]).to_radians().sin()),
            Cos => Value::Real(real(&args[0]).to_radians().cos()),
            Sqrt => {
                let x = real(&args[0]);
                if x < 0.0 {
                    return Err(format!("sqrt of a negative number ({})", crate::vm::format_real(x)));
                }
                Value::Real(x.sqrt())
            }
            Round => {
                let r = real(&args[0]).round();
                if !(-9.2e18..=9.2e18).contains(&r) {
                    return Err("number too large: the result exceeds the integer limits".to_string());
                }
                Value::Int(r as i64)
            }
            Window => {
                let (w, h) = (int(&args[0]), int(&args[1]));
                if w <= 0 || h <= 0 || w > 10_000 || h > 10_000 {
                    return Err(format!("the window size must be between 1 and 10000, here it is {} x {}", w, h));
                }
                // a new main window: close the previous one and any extra windows
                self.windows.clear();
                self.current = 0;
                self.graphics = None;
                self.graphics = Some(Graphics::new(w as usize, h as usize, text(&args[2]))?);
                self.windows.push(None);
                if !self.gpu3d_wanted {
                    self.set_gpu3d(false);
                }
                Value::Null
            }
            Open => Value::Bool(self.window_open(1)),
            Show => {
                self.show_all()?;
                Value::Null
            }
            Clear => {
                let c = parse_color(text(&args[0]))?;
                self.window()?.canvas.clear(c);
                Value::Null
            }
            Rect => {
                let c = parse_color(text(&args[4]))?;
                let (x, y, w, h) = (real(&args[0]), real(&args[1]), real(&args[2]), real(&args[3]));
                self.window()?.canvas.rect(x, y, w, h, c);
                Value::Null
            }
            Circle => {
                let c = parse_color(text(&args[3]))?;
                let (x, y, r) = (real(&args[0]), real(&args[1]), real(&args[2]));
                self.window()?.canvas.circle(x, y, r, c);
                Value::Null
            }
            Line => {
                let c = parse_color(text(&args[4]))?;
                let (x1, y1, x2, y2) = (real(&args[0]), real(&args[1]), real(&args[2]), real(&args[3]));
                self.window()?.canvas.line(x1, y1, x2, y2, c);
                Value::Null
            }
            Text => {
                let c = parse_color(text(&args[3]))?;
                let (x, y) = (real(&args[0]), real(&args[1]));
                let g = self.graphics.as_mut().ok_or_else(|| NO_WINDOW.to_string())?;
                self.fonts.draw(&mut g.canvas, x, y, text(&args[2]), c)?;
                Value::Null
            }
            Font => {
                self.fonts.set(text(&args[0]), int(&args[1]))?;
                Value::Null
            }
            TextWidth => Value::Int(self.fonts.width(text(&args[0]))?),
            RandomFloat => Value::Real((self.next_random() >> 11) as f64 / (1u64 << 53) as f64),
            Stop => Value::Null, // the VM ends the program after this call
            Key => Value::Bool(self.window()?.key(text(&args[0]))?),
            GwgKey => Value::Bool(self.window()?.key(text(&args[0]))?),
            GwgAxis => {
                let neg = self.window()?.key(text(&args[0]))?;
                let pos = self.window()?.key(text(&args[1]))?;
                Value::Int(pos as i64 - neg as i64)
            }
            GwgSprite => {
                let (x, y, w, h) = (real(&args[0]), real(&args[1]), real(&args[2]), real(&args[3]));
                let c = parse_color(text(&args[4]))?;
                self.window()?.canvas.rect(x, y, w, h, c);
                Value::Null
            }
            GwgTile => {
                let (x, y, s) = (real(&args[0]), real(&args[1]), real(&args[2]));
                let c = parse_color(text(&args[3]))?;
                self.window()?.canvas.rect(x, y, s, s, c);
                Value::Null
            }
            MouseX => Value::Int(self.window()?.mouse().0),
            MouseY => Value::Int(self.window()?.mouse().1),
            Click => Value::Bool(self.window()?.click()),
            Message => {
                dialogs::message(text(&args[0]))?;
                Value::Null
            }
            Confirm => Value::Bool(dialogs::confirm(text(&args[0]))?),
            Ask => Value::Str(dialogs::ask(text(&args[0]))?.into()),
            Camera => {
                let s = &mut self.window()?.scene;
                s.cam = Vec3::new(real(&args[0]), real(&args[1]), real(&args[2]));
                s.turn = real(&args[3]);
                s.tilt = real(&args[4]);
                Value::Null
            }
            Rotate => {
                self.window()?.scene.rot = (real(&args[0]), real(&args[1]), real(&args[2]));
                Value::Null
            }
            Cube | Sphere => {
                let c = parse_color(text(&args[4]))?;
                let center = Vec3::new(real(&args[0]), real(&args[1]), real(&args[2]));
                let g = self.window()?;
                if b == Cube {
                    g.scene.cube(&mut g.canvas, center, real(&args[3]), c);
                } else {
                    g.scene.sphere(&mut g.canvas, center, real(&args[3]), c);
                }
                Value::Null
            }
            Box3 => {
                let c = parse_color(text(&args[6]))?;
                let center = Vec3::new(real(&args[0]), real(&args[1]), real(&args[2]));
                let size = Vec3::new(real(&args[3]), real(&args[4]), real(&args[5]));
                let g = self.window()?;
                g.scene.box_(&mut g.canvas, center, size, c);
                Value::Null
            }
            Triangle3 => {
                let c = parse_color(text(&args[9]))?;
                let p = |k: usize| Vec3::new(real(&args[k]), real(&args[k + 1]), real(&args[k + 2]));
                let g = self.window()?;
                g.scene.triangle(&mut g.canvas, p(0), p(3), p(6), c, true);
                Value::Null
            }
            Gpu3d => {
                self.set_gpu3d(matches!(args[0], Value::Bool(true)));
                Value::Null
            }
            Gpu3dActive => {
                let g = self.window()?;
                if g.canvas.gpu3d && !crate::render3d::gpu_works() {
                    g.canvas.gpu3d = false;
                }
                Value::Bool(g.canvas.gpu3d)
            }
            ModelLoad => {
                let m = crate::model3d::load(text(&args[0]))?;
                self.models.push(m);
                Value::Int(self.models.len() as i64)
            }
            ModelNew => {
                self.models.push(crate::model3d::Model::default());
                Value::Int(self.models.len() as i64)
            }
            ModelTriangle => {
                let c = parse_color(text(&args[10]))?;
                let p = |k: usize| Vec3::new(real(&args[k]), real(&args[k + 1]), real(&args[k + 2]));
                let tri = crate::model3d::ModelTri { p: [p(1), p(4), p(7)], color: c, two_sided: true };
                self.model(int(&args[0]), "model.triangle")?.tris.push(tri);
                Value::Null
            }
            ModelDraw => {
                let id = int(&args[0]);
                self.model(id, "model.draw")?;
                let at = Vec3::new(real(&args[1]), real(&args[2]), real(&args[3]));
                let scale = real(&args[4]);
                let g = self.graphics.as_mut().ok_or_else(|| NO_WINDOW.to_string())?;
                let m = &self.models[(id - 1) as usize];
                g.scene.model(&mut g.canvas, at, scale, m);
                Value::Null
            }
            ModelColor => {
                let c = text(&args[1]);
                let tint = if c.is_empty() { None } else { Some(parse_color(c)?) };
                self.model(int(&args[0]), "model.color")?.tint = tint;
                Value::Null
            }
            ModelTriangles => Value::Int(self.model(int(&args[0]), "model.triangles")?.tris.len() as i64),
            ModelWidth | ModelHeight | ModelDepth => {
                let who = match b {
                    ModelWidth => "model.width",
                    ModelHeight => "model.height",
                    _ => "model.depth",
                };
                let (lo, hi) = self.model(int(&args[0]), who)?.bounds();
                Value::Real(match b {
                    ModelWidth => hi.x - lo.x,
                    ModelHeight => hi.y - lo.y,
                    _ => hi.z - lo.z,
                })
            }
            ModelCenter => {
                let m = self.model(int(&args[0]), "model.center")?;
                let (lo, hi) = m.bounds();
                m.shift((lo + hi) * 0.5);
                Value::Null
            }
            GtqPanel => {
                let c = parse_color(text(&args[4]))?;
                let (x, y, w, h) = (real(&args[0]), real(&args[1]), real(&args[2]), real(&args[3]));
                self.window()?.canvas.rect(x, y, w, h, c);
                Value::Null
            }
            GtqLabel => {
                let c = parse_color(text(&args[3]))?;
                let (x, y) = (real(&args[0]), real(&args[1]));
                let g = self.graphics.as_mut().ok_or_else(|| NO_WINDOW.to_string())?;
                self.fonts.draw(&mut g.canvas, x, y, text(&args[2]), c)?;
                Value::Null
            }
            GtqButton => {
                let (x, y, w, h) = (real(&args[0]), real(&args[1]), real(&args[2]), real(&args[3]));
                let label = text(&args[4]).to_string();
                let (hover, down) = {
                    let g = self.graphics.as_ref().ok_or_else(|| NO_WINDOW.to_string())?;
                    let (mx, my) = g.mouse();
                    let (mx, my) = (mx as f64, my as f64);
                    (mx >= x && mx <= x + w && my >= y && my <= y + h, g.click())
                };
                let pressed = hover && down && !self.prev_down;
                let bg = crate::gui::ui_color(if hover {
                    if down {
                        "#2d3748"
                    } else {
                        "#4a5568"
                    }
                } else {
                    "#374151"
                })?;
                let white = crate::gui::ui_color("#e2e8f0")?;
                let tw = self.fonts.width(&label).unwrap_or(0) as f64;
                let g = self.graphics.as_mut().ok_or_else(|| NO_WINDOW.to_string())?;
                g.canvas.rect(x, y, w, h, bg);
                let tx = (x + (w - tw) / 2.0).max(x + 2.0);
                let fh = self.fonts.height();
                self.fonts.draw(&mut g.canvas, tx, y + (h - fh) / 2.0, &label, white)?;
                Value::Bool(pressed)
            }
            GtqCheckbox => {
                let (x, y) = (real(&args[0]), real(&args[1]));
                let label = text(&args[2]).to_string();
                let checked = matches!(&args[3], Value::Bool(true));
                let box_sz = 16.0;
                let (hover, down) = {
                    let g = self.graphics.as_ref().ok_or_else(|| NO_WINDOW.to_string())?;
                    let (mx, my) = g.mouse();
                    let (mx, my) = (mx as f64, my as f64);
                    (mx >= x && mx <= x + box_sz && my >= y && my <= y + box_sz, g.click())
                };
                let new_checked = if hover && down && !self.prev_down { !checked } else { checked };
                let border = crate::gui::ui_color("#888888")?;
                let fill = crate::gui::ui_color("#374151")?;
                let mark = crate::gui::ui_color("#22c55e")?;
                let white = crate::gui::ui_color("#dddddd")?;
                let g = self.graphics.as_mut().ok_or_else(|| NO_WINDOW.to_string())?;
                g.canvas.rect(x, y, box_sz, box_sz, fill);
                g.canvas.line(x, y, x + box_sz, y, border);
                g.canvas.line(x, y + box_sz, x + box_sz, y + box_sz, border);
                g.canvas.line(x, y, x, y + box_sz, border);
                g.canvas.line(x + box_sz, y, x + box_sz, y + box_sz, border);
                if new_checked {
                    g.canvas.rect(x + 4.0, y + 4.0, box_sz - 8.0, box_sz - 8.0, mark);
                }
                self.fonts.draw(&mut g.canvas, x + box_sz + 8.0, y + 2.0, &label, white)?;
                Value::Bool(new_checked)
            }
            GtqSlider => {
                let (x, y, w) = (real(&args[0]), real(&args[1]), real(&args[2]));
                let (val, lo, hi) = (real(&args[3]), real(&args[4]), real(&args[5]));
                let (hover, down, mxf) = {
                    let g = self.graphics.as_ref().ok_or_else(|| NO_WINDOW.to_string())?;
                    let (mx, my) = g.mouse();
                    let (mx, my) = (mx as f64, my as f64);
                    (my >= y - 8.0 && my <= y + 8.0 && mx >= x && mx <= x + w, g.click(), mx)
                };
                let mut v = val;
                if hover && down && hi > lo && w > 0.0 {
                    v = lo + ((mxf - x) / w).clamp(0.0, 1.0) * (hi - lo);
                }
                let track = crate::gui::ui_color("#374151")?;
                let knob = crate::gui::ui_color("#60a5fa")?;
                let t = if hi > lo { ((v - lo) / (hi - lo)).clamp(0.0, 1.0) } else { 0.0 };
                let g = self.graphics.as_mut().ok_or_else(|| NO_WINDOW.to_string())?;
                g.canvas.rect(x, y - 2.0, w, 4.0, track);
                g.canvas.circle(x + t * w, y, 8.0, knob);
                Value::Real(v)
            }
            GtqRadio => {
                let (x, y) = (real(&args[0]), real(&args[1]));
                let label = text(&args[2]).to_string();
                let selected = matches!(&args[3], Value::Bool(true));
                let r = 8.0;
                let (hover, down) = {
                    let g = self.graphics.as_ref().ok_or_else(|| NO_WINDOW.to_string())?;
                    let (mx, my) = g.mouse();
                    (((mx as f64 - (x + r)).powi(2) + (my as f64 - (y + r)).powi(2)).sqrt() <= r + 2.0, g.click())
                };
                let clicked = hover && down && !self.prev_down;
                let (outer, fill, dot, white) =
                    (crate::gui::ui_color("#888888")?, crate::gui::ui_color("#374151")?, crate::gui::ui_color("#60a5fa")?, crate::gui::ui_color("#dddddd")?);
                let g = self.graphics.as_mut().ok_or_else(|| NO_WINDOW.to_string())?;
                g.canvas.circle(x + r, y + r, r, outer);
                g.canvas.circle(x + r, y + r, r - 1.5, fill);
                if selected {
                    g.canvas.circle(x + r, y + r, r - 4.0, dot);
                }
                self.fonts.draw(&mut g.canvas, x + 2.0 * r + 8.0, y + 2.0, &label, white)?;
                Value::Bool(clicked)
            }
            GtqToggle => {
                let (x, y) = (real(&args[0]), real(&args[1]));
                let label = text(&args[2]).to_string();
                let on = matches!(&args[3], Value::Bool(true));
                let (w, h) = (40.0, 18.0);
                let (hover, down) = {
                    let g = self.graphics.as_ref().ok_or_else(|| NO_WINDOW.to_string())?;
                    let (mx, my) = g.mouse();
                    let (mx, my) = (mx as f64, my as f64);
                    (mx >= x && mx <= x + w && my >= y && my <= y + h, g.click())
                };
                let new_on = if hover && down && !self.prev_down { !on } else { on };
                let (track, knob, white) =
                    (crate::gui::ui_color(if new_on { "#22c55e" } else { "#4a5568" })?, parse_color("#f8fafc")?, crate::gui::ui_color("#dddddd")?);
                let g = self.graphics.as_mut().ok_or_else(|| NO_WINDOW.to_string())?;
                g.canvas.rect(x, y, w, h, track);
                let kx = if new_on { x + w - h / 2.0 - 2.0 } else { x + h / 2.0 + 2.0 };
                g.canvas.circle(kx, y + h / 2.0, h / 2.0 - 2.0, knob);
                self.fonts.draw(&mut g.canvas, x + w + 8.0, y + 1.0, &label, white)?;
                Value::Bool(new_on)
            }
            GtqProgress => {
                let (x, y, w, val, maxv) =
                    (real(&args[0]), real(&args[1]), real(&args[2]), real(&args[3]), real(&args[4]));
                let h = 14.0;
                let t = if maxv > 0.0 { (val / maxv).clamp(0.0, 1.0) } else { 0.0 };
                let (bg, fg) = (crate::gui::ui_color("#374151")?, crate::gui::ui_color("#60a5fa")?);
                let g = self.window()?;
                g.canvas.rect(x, y, w, h, bg);
                g.canvas.rect(x, y, w * t, h, fg);
                Value::Null
            }
            GtqSeparator => {
                let (x, y, w) = (real(&args[0]), real(&args[1]), real(&args[2]));
                let c = crate::gui::ui_color("#475569")?;
                self.window()?.canvas.line(x, y, x + w, y, c);
                Value::Null
            }
            GtqGroupbox => {
                let (x, y, w, h) = (real(&args[0]), real(&args[1]), real(&args[2]), real(&args[3]));
                let title = text(&args[4]).to_string();
                let (border, white) = (crate::gui::ui_color("#475569")?, crate::gui::ui_color("#94a3b8")?);
                let g = self.graphics.as_mut().ok_or_else(|| NO_WINDOW.to_string())?;
                g.canvas.line(x, y, x + w, y, border);
                g.canvas.line(x, y + h, x + w, y + h, border);
                g.canvas.line(x, y, x, y + h, border);
                g.canvas.line(x + w, y, x + w, y + h, border);
                self.fonts.draw(&mut g.canvas, x + 8.0, y - 7.0, &title, white)?;
                Value::Null
            }
            GtqSpinbox => {
                let (x, y, val, step, minv, maxv) =
                    (real(&args[0]), real(&args[1]), real(&args[2]), real(&args[3]), real(&args[4]), real(&args[5]));
                let (bw, fw, h) = (22.0, 60.0, 24.0);
                let (mx, my, down) = {
                    let g = self.graphics.as_ref().ok_or_else(|| NO_WINDOW.to_string())?;
                    let (a, b) = g.mouse();
                    (a as f64, b as f64, g.click())
                };
                let edge = down && !self.prev_down;
                let over = |bx: f64| mx >= bx && mx <= bx + bw && my >= y && my <= y + h;
                let mut v = val;
                if edge && over(x) {
                    v = (v - step).max(minv);
                }
                if edge && over(x + bw + fw) {
                    v = (v + step).min(maxv);
                }
                let (btn, box_c, white) = (crate::gui::ui_color("#4a5568")?, crate::gui::ui_color("#1f2937")?, crate::gui::ui_color("#e2e8f0")?);
                let txt = crate::vm::format_real(v);
                let g = self.graphics.as_mut().ok_or_else(|| NO_WINDOW.to_string())?;
                g.canvas.rect(x, y, bw, h, btn);
                g.canvas.rect(x + bw, y, fw, h, box_c);
                g.canvas.rect(x + bw + fw, y, bw, h, btn);
                self.fonts.draw(&mut g.canvas, x + 8.0, y + 4.0, "-", white)?;
                self.fonts.draw(&mut g.canvas, x + bw + fw + 7.0, y + 4.0, "+", white)?;
                self.fonts.draw(&mut g.canvas, x + bw + 8.0, y + 4.0, &txt, white)?;
                Value::Real(v)
            }
            GtqSelector => {
                let (x, y, w) = (real(&args[0]), real(&args[1]), real(&args[2]));
                let opts: Vec<String> = text(&args[3]).split(',').map(|s| s.trim().to_string()).collect();
                let n = opts.len().max(1);
                let idx = int(&args[4]).rem_euclid(n as i64) as usize;
                let h = 24.0;
                let (hover, down) = {
                    let g = self.graphics.as_ref().ok_or_else(|| NO_WINDOW.to_string())?;
                    let (a, b) = g.mouse();
                    let (a, b) = (a as f64, b as f64);
                    (a >= x && a <= x + w && b >= y && b <= y + h, g.click())
                };
                let new_idx = if hover && down && !self.prev_down { (idx + 1) % n } else { idx };
                let (bg, white) = (crate::gui::ui_color(if hover { "#4a5568" } else { "#374151" })?, crate::gui::ui_color("#e2e8f0")?);
                let shown = opts.get(new_idx).cloned().unwrap_or_default();
                let g = self.graphics.as_mut().ok_or_else(|| NO_WINDOW.to_string())?;
                g.canvas.rect(x, y, w, h, bg);
                self.fonts.draw(&mut g.canvas, x + 8.0, y + 4.0, &shown, white)?;
                self.fonts.draw(&mut g.canvas, x + w - 14.0, y + 4.0, ">", white)?;
                Value::Int(new_idx as i64)
            }
            GtqTextbox => {
                let (x, y, w, h) = (real(&args[0]), real(&args[1]), real(&args[2]), real(&args[3]));
                Value::Str(self.text_field(x, y, w, h, text(&args[4]), false)?.into())
            }
            GtqPassword => {
                let (x, y, w, h) = (real(&args[0]), real(&args[1]), real(&args[2]), real(&args[3]));
                Value::Str(self.text_field(x, y, w, h, text(&args[4]), true)?.into())
            }
            GtqTextarea => {
                let (x, y, w, h) = (real(&args[0]), real(&args[1]), real(&args[2]), real(&args[3]));
                Value::Str(self.text_area(x, y, w, h, text(&args[4]))?.into())
            }
            GtqListbox => {
                let (x, y, w, h) = (real(&args[0]), real(&args[1]), real(&args[2]), real(&args[3]));
                let rows = crate::gui::strings_of(&args[4]).into_iter().map(|s| vec![s]).collect();
                Value::Int(self.grid_view(x, y, w, h, None, rows, int(&args[5]))?)
            }
            GtqTable => {
                let (x, y, w, h) = (real(&args[0]), real(&args[1]), real(&args[2]), real(&args[3]));
                let headers = crate::gui::strings_of(&args[4]);
                let rows = match &args[5] {
                    Value::Seq(q) => q.borrow().iter().map(crate::gui::strings_of).collect(),
                    _ => Vec::new(),
                };
                Value::Int(self.grid_view(x, y, w, h, Some(headers), rows, int(&args[6]))?)
            }
            GtqActivated => Value::Bool(self.gui.activated.is_some()),
            GtqMenubar => Value::Str(self.menubar(&crate::gui::strings_of(&args[0]))?.into()),
            GtqOpenFile => Value::Str(dialogs::open_file(text(&args[0]), text(&args[1]))?.into()),
            GtqSaveFile => Value::Str(dialogs::save_file(text(&args[0]), text(&args[1]), text(&args[2]))?.into()),
            GtqChooseFolder => Value::Str(dialogs::choose_folder(text(&args[0]))?.into()),
            GtqChooseColor => Value::Str(dialogs::choose_color(text(&args[0]))?.into()),
            GtqColumn => {
                self.column(real(&args[0]), real(&args[1]), real(&args[2]), real(&args[3]));
                Value::Null
            }
            GtqRow => Value::Real(self.row(real(&args[0]))?),
            GtqColumnX => Value::Real(self.column_part(true)?),
            GtqColumnW => Value::Real(self.column_part(false)?),
            GtqFormText => Value::Str(self.form_field(text(&args[0]), text(&args[1]), false)?.into()),
            GtqFormPassword => Value::Str(self.form_field(text(&args[0]), text(&args[1]), true)?.into()),
            GtqWindow => Value::Int(self.new_window(int(&args[0]), int(&args[1]), text(&args[2]))?),
            GtqUse => {
                self.use_window(int(&args[0]))?;
                Value::Null
            }
            GtqIsOpen => Value::Bool(self.window_open(int(&args[0]))),
            GtqClose => {
                self.close_window_n(int(&args[0]))?;
                Value::Null
            }
            GtqContextMenu => {
                let (x, y, w, h) = (real(&args[0]), real(&args[1]), real(&args[2]), real(&args[3]));
                Value::Str(self.context_menu(x, y, w, h, &crate::gui::strings_of(&args[4]))?.into())
            }
            GtqSubmitted => Value::Bool(self.gui.submitted.is_some()),
            GtqTheme => {
                let name = text(&args[0]).trim().to_lowercase();
                crate::gui::set_light(name == "light");
                self.gui.theme = match name.as_str() {
                    "dark" => crate::gui::Theme::dark(),
                    "light" => crate::gui::Theme::light(),
                    other => return Err(format!("gtq.theme: \"{}\" is not a theme: use \"dark\" or \"light\"", other)),
                };
                Value::Null
            }
            GtqThemeColor => Value::Str(self.theme_color(text(&args[0]))?.into()),
            Screenshot => {
                let path = text(&args[0]);
                let png = self.window()?.canvas.to_png();
                std::fs::write(path, png).map_err(|e| format!("screenshot: cannot write \"{}\": {}", path, e))?;
                Value::Null
            }
            GtqVslider => {
                let (x, y, h) = (real(&args[0]), real(&args[1]), real(&args[2]));
                let (val, lo, hi) = (real(&args[3]), real(&args[4]), real(&args[5]));
                let (hover, down, myf) = {
                    let g = self.graphics.as_ref().ok_or_else(|| NO_WINDOW.to_string())?;
                    let (a, b) = g.mouse();
                    let (a, b) = (a as f64, b as f64);
                    (a >= x - 8.0 && a <= x + 8.0 && b >= y && b <= y + h, g.click(), b)
                };
                let mut v = val;
                if hover && down && hi > lo && h > 0.0 {
                    v = hi - ((myf - y) / h).clamp(0.0, 1.0) * (hi - lo);
                }
                let (track, knob) = (crate::gui::ui_color("#374151")?, crate::gui::ui_color("#60a5fa")?);
                let t = if hi > lo { ((v - lo) / (hi - lo)).clamp(0.0, 1.0) } else { 0.0 };
                let g = self.graphics.as_mut().ok_or_else(|| NO_WINDOW.to_string())?;
                g.canvas.rect(x - 2.0, y, 4.0, h, track);
                g.canvas.circle(x, y + (1.0 - t) * h, 8.0, knob);
                Value::Real(v)
            }
            GtqHovered => {
                let (x, y, w, h) = (real(&args[0]), real(&args[1]), real(&args[2]), real(&args[3]));
                let g = self.graphics.as_ref().ok_or_else(|| NO_WINDOW.to_string())?;
                let (mx, my) = g.mouse();
                let (mx, my) = (mx as f64, my as f64);
                Value::Bool(mx >= x && mx <= x + w && my >= y && my <= y + h)
            }
            GtqClicked => {
                let (x, y, w, h) = (real(&args[0]), real(&args[1]), real(&args[2]), real(&args[3]));
                let (hover, down) = {
                    let g = self.graphics.as_ref().ok_or_else(|| NO_WINDOW.to_string())?;
                    let (mx, my) = g.mouse();
                    let (mx, my) = (mx as f64, my as f64);
                    (mx >= x && mx <= x + w && my >= y && my <= y + h, g.click())
                };
                Value::Bool(hover && down && !self.prev_down)
            }
            // ---- gtq batch G: display widgets ----
            GtqCard => {
                let (x, y, w, h) = (real(&args[0]), real(&args[1]), real(&args[2]), real(&args[3]));
                let bg = parse_color(text(&args[4]))?;
                self.window()?.canvas.rect(x, y, w, h, bg);
                Value::Null
            }
            GtqCardHeader => {
                let (x, y, w) = (real(&args[0]), real(&args[1]), real(&args[2]));
                let title = text(&args[3]).to_string();
                let (bg, line, white) = (crate::gui::ui_color("#1e293b")?, crate::gui::ui_color("#334155")?, crate::gui::ui_color("#e2e8f0")?);
                let g = self.graphics.as_mut().ok_or_else(|| NO_WINDOW.to_string())?;
                g.canvas.rect(x, y, w, 30.0, bg);
                g.canvas.line(x, y + 30.0, x + w, y + 30.0, line);
                self.fonts.draw(&mut g.canvas, x + 10.0, y + 9.0, &title, white)?;
                Value::Null
            }
            GtqBadge => {
                let (x, y) = (real(&args[0]), real(&args[1]));
                let label = text(&args[2]).to_string();
                let (bg, white) = (parse_color(text(&args[3]))?, crate::gui::ui_color("#ffffff")?);
                let tw = self.fonts.width(&label).unwrap_or(0) as f64;
                let g = self.graphics.as_mut().ok_or_else(|| NO_WINDOW.to_string())?;
                g.canvas.rect(x, y, tw + 16.0, 20.0, bg);
                self.fonts.draw(&mut g.canvas, x + 8.0, y + 4.0, &label, white)?;
                Value::Null
            }
            GtqChip => {
                let (x, y) = (real(&args[0]), real(&args[1]));
                let label = text(&args[2]).to_string();
                let (fg, bg) = (parse_color(text(&args[3]))?, crate::gui::ui_color("#1e293b")?);
                let tw = self.fonts.width(&label).unwrap_or(0) as f64;
                let (w, h) = (tw + 18.0, 22.0);
                let g = self.graphics.as_mut().ok_or_else(|| NO_WINDOW.to_string())?;
                g.canvas.rect(x, y, w, h, bg);
                g.canvas.line(x, y, x + w, y, fg);
                g.canvas.line(x, y + h, x + w, y + h, fg);
                g.canvas.line(x, y, x, y + h, fg);
                g.canvas.line(x + w, y, x + w, y + h, fg);
                self.fonts.draw(&mut g.canvas, x + 9.0, y + 5.0, &label, fg)?;
                Value::Null
            }
            GtqPill => {
                let (x, y) = (real(&args[0]), real(&args[1]));
                let label = text(&args[2]).to_string();
                let (bg, white) = (parse_color(text(&args[3]))?, crate::gui::ui_color("#ffffff")?);
                let tw = self.fonts.width(&label).unwrap_or(0) as f64;
                let (w, h) = (tw + 20.0, 22.0);
                let g = self.graphics.as_mut().ok_or_else(|| NO_WINDOW.to_string())?;
                g.canvas.rect(x + h / 2.0, y, w - h, h, bg);
                g.canvas.circle(x + h / 2.0, y + h / 2.0, h / 2.0, bg);
                g.canvas.circle(x + w - h / 2.0, y + h / 2.0, h / 2.0, bg);
                self.fonts.draw(&mut g.canvas, x + 10.0, y + 5.0, &label, white)?;
                Value::Null
            }
            GtqAvatar => {
                let (x, y, size) = (real(&args[0]), real(&args[1]), real(&args[2]));
                let initial = text(&args[3]).to_string();
                let (bg, white) = (parse_color(text(&args[4]))?, crate::gui::ui_color("#ffffff")?);
                let g = self.graphics.as_mut().ok_or_else(|| NO_WINDOW.to_string())?;
                g.canvas.circle(x + size / 2.0, y + size / 2.0, size / 2.0, bg);
                self.fonts.draw(&mut g.canvas, x + size / 2.0 - 4.0, y + size / 2.0 - 6.0, &initial, white)?;
                Value::Null
            }
            GtqStatusDot => {
                let (x, y) = (real(&args[0]), real(&args[1]));
                let c = parse_color(text(&args[2]))?;
                self.window()?.canvas.circle(x + 5.0, y + 5.0, 5.0, c);
                Value::Null
            }
            GtqVdivider => {
                let (x, y, h) = (real(&args[0]), real(&args[1]), real(&args[2]));
                let c = crate::gui::ui_color("#475569")?;
                self.window()?.canvas.line(x, y, x, y + h, c);
                Value::Null
            }
            GtqTooltip => {
                let (x, y) = (real(&args[0]), real(&args[1]));
                let label = text(&args[2]).to_string();
                let (bg, white) = (crate::gui::ui_color("#0b1220")?, crate::gui::ui_color("#e2e8f0")?);
                let tw = self.fonts.width(&label).unwrap_or(0) as f64;
                let g = self.graphics.as_mut().ok_or_else(|| NO_WINDOW.to_string())?;
                g.canvas.rect(x, y, tw + 16.0, 24.0, bg);
                self.fonts.draw(&mut g.canvas, x + 8.0, y + 6.0, &label, white)?;
                Value::Null
            }
            GtqToast => {
                let (x, y, w) = (real(&args[0]), real(&args[1]), real(&args[2]));
                let label = text(&args[3]).to_string();
                let (accent, bg, white) =
                    (parse_color(text(&args[4]))?, crate::gui::ui_color("#1e293b")?, crate::gui::ui_color("#e2e8f0")?);
                let g = self.graphics.as_mut().ok_or_else(|| NO_WINDOW.to_string())?;
                g.canvas.rect(x, y, w, 40.0, bg);
                g.canvas.rect(x, y, 5.0, 40.0, accent);
                self.fonts.draw(&mut g.canvas, x + 16.0, y + 14.0, &label, white)?;
                Value::Null
            }
            GtqGauge => {
                let (x, y, r, val, maxv) =
                    (real(&args[0]), real(&args[1]), real(&args[2]), real(&args[3]), real(&args[4]));
                let t = if maxv > 0.0 { (val / maxv).clamp(0.0, 1.0) } else { 0.0 };
                let (track, fg) = (crate::gui::ui_color("#374151")?, crate::gui::ui_color("#60a5fa")?);
                let (cx, cy) = (x + r, y + r);
                let g = self.graphics.as_mut().ok_or_else(|| NO_WINDOW.to_string())?;
                let n = 40;
                for k in 0..n {
                    let a0 = std::f64::consts::PI + k as f64 / n as f64 * std::f64::consts::PI;
                    let a1 = std::f64::consts::PI + (k + 1) as f64 / n as f64 * std::f64::consts::PI;
                    let col = if (k as f64 / n as f64) < t { fg } else { track };
                    g.canvas.line(cx + r * a0.cos(), cy + r * a0.sin(), cx + r * a1.cos(), cy + r * a1.sin(), col);
                }
                Value::Null
            }
            GtqMeter => {
                let (x, y, w, val, maxv) =
                    (real(&args[0]), real(&args[1]), real(&args[2]), real(&args[3]), real(&args[4]));
                let fg = parse_color(text(&args[5]))?;
                let bg = crate::gui::ui_color("#374151")?;
                let t = if maxv > 0.0 { (val / maxv).clamp(0.0, 1.0) } else { 0.0 };
                let g = self.graphics.as_mut().ok_or_else(|| NO_WINDOW.to_string())?;
                g.canvas.rect(x, y, w, 12.0, bg);
                g.canvas.rect(x, y, w * t, 12.0, fg);
                Value::Null
            }
            GtqSpinner => {
                let (x, y, r, phase) = (real(&args[0]), real(&args[1]), real(&args[2]), real(&args[3]));
                let (track, fg) = (crate::gui::ui_color("#334155")?, crate::gui::ui_color("#60a5fa")?);
                let (cx, cy) = (x + r, y + r);
                let start = phase * std::f64::consts::TAU;
                let g = self.graphics.as_mut().ok_or_else(|| NO_WINDOW.to_string())?;
                let n = 32;
                for k in 0..n {
                    let a0 = k as f64 / n as f64 * std::f64::consts::TAU;
                    let a1 = (k + 1) as f64 / n as f64 * std::f64::consts::TAU;
                    let rel = (a0 - start).rem_euclid(std::f64::consts::TAU);
                    let col = if rel < 0.3 * std::f64::consts::TAU { fg } else { track };
                    g.canvas.line(cx + r * a0.cos(), cy + r * a0.sin(), cx + r * a1.cos(), cy + r * a1.sin(), col);
                }
                Value::Null
            }
            GtqTitlebar => {
                let (x, y, w) = (real(&args[0]), real(&args[1]), real(&args[2]));
                let title = text(&args[3]).to_string();
                let (bg, white) = (crate::gui::ui_color("#0b1220")?, crate::gui::ui_color("#e2e8f0")?);
                let g = self.graphics.as_mut().ok_or_else(|| NO_WINDOW.to_string())?;
                g.canvas.rect(x, y, w, 34.0, bg);
                self.fonts.draw(&mut g.canvas, x + 12.0, y + 11.0, &title, white)?;
                Value::Null
            }
            GtqStatusbar => {
                let (x, y, w) = (real(&args[0]), real(&args[1]), real(&args[2]));
                let txt = text(&args[3]).to_string();
                let (bg, gray) = (crate::gui::ui_color("#1e293b")?, crate::gui::ui_color("#94a3b8")?);
                let g = self.graphics.as_mut().ok_or_else(|| NO_WINDOW.to_string())?;
                g.canvas.rect(x, y, w, 24.0, bg);
                self.fonts.draw(&mut g.canvas, x + 10.0, y + 6.0, &txt, gray)?;
                Value::Null
            }
            GtqToolbar => {
                let (x, y, w, h) = (real(&args[0]), real(&args[1]), real(&args[2]), real(&args[3]));
                let (bg, line) = (crate::gui::ui_color("#1e293b")?, crate::gui::ui_color("#334155")?);
                let g = self.graphics.as_mut().ok_or_else(|| NO_WINDOW.to_string())?;
                g.canvas.rect(x, y, w, h, bg);
                g.canvas.line(x, y + h, x + w, y + h, line);
                Value::Null
            }
            GtqBreadcrumb => {
                let (x, y) = (real(&args[0]), real(&args[1]));
                let txt = text(&args[2]).to_string();
                let gray = crate::gui::ui_color("#94a3b8")?;
                let g = self.graphics.as_mut().ok_or_else(|| NO_WINDOW.to_string())?;
                self.fonts.draw(&mut g.canvas, x, y, &txt, gray)?;
                Value::Null
            }
            GtqKbd => {
                let (x, y) = (real(&args[0]), real(&args[1]));
                let label = text(&args[2]).to_string();
                let (bg, border, white) =
                    (crate::gui::ui_color("#334155")?, crate::gui::ui_color("#64748b")?, crate::gui::ui_color("#e2e8f0")?);
                let tw = self.fonts.width(&label).unwrap_or(0) as f64;
                let (w, h) = (tw + 14.0, 22.0);
                let g = self.graphics.as_mut().ok_or_else(|| NO_WINDOW.to_string())?;
                g.canvas.rect(x, y, w, h, bg);
                g.canvas.line(x, y, x + w, y, border);
                g.canvas.line(x, y + h, x + w, y + h, border);
                g.canvas.line(x, y, x, y + h, border);
                g.canvas.line(x + w, y, x + w, y + h, border);
                self.fonts.draw(&mut g.canvas, x + 7.0, y + 5.0, &label, white)?;
                Value::Null
            }
            GtqProgressRing => {
                let (x, y, r, val, maxv) =
                    (real(&args[0]), real(&args[1]), real(&args[2]), real(&args[3]), real(&args[4]));
                let t = if maxv > 0.0 { (val / maxv).clamp(0.0, 1.0) } else { 0.0 };
                let (track, fg) = (crate::gui::ui_color("#374151")?, crate::gui::ui_color("#60a5fa")?);
                let (cx, cy) = (x + r, y + r);
                let g = self.graphics.as_mut().ok_or_else(|| NO_WINDOW.to_string())?;
                let n = 48;
                for k in 0..n {
                    let base = -std::f64::consts::FRAC_PI_2;
                    let a0 = base + k as f64 / n as f64 * std::f64::consts::TAU;
                    let a1 = base + (k + 1) as f64 / n as f64 * std::f64::consts::TAU;
                    let col = if (k as f64 / n as f64) < t { fg } else { track };
                    g.canvas.line(cx + r * a0.cos(), cy + r * a0.sin(), cx + r * a1.cos(), cy + r * a1.sin(), col);
                }
                Value::Null
            }
            GtqSkeleton => {
                let (x, y, w, h) = (real(&args[0]), real(&args[1]), real(&args[2]), real(&args[3]));
                let c = crate::gui::ui_color("#334155")?;
                self.window()?.canvas.rect(x, y, w, h, c);
                Value::Null
            }
            GtqImagePlaceholder => {
                let (x, y, w, h) = (real(&args[0]), real(&args[1]), real(&args[2]), real(&args[3]));
                let (bg, line) = (crate::gui::ui_color("#1e293b")?, crate::gui::ui_color("#475569")?);
                let g = self.graphics.as_mut().ok_or_else(|| NO_WINDOW.to_string())?;
                g.canvas.rect(x, y, w, h, bg);
                g.canvas.line(x, y, x + w, y, line);
                g.canvas.line(x, y + h, x + w, y + h, line);
                g.canvas.line(x, y, x, y + h, line);
                g.canvas.line(x + w, y, x + w, y + h, line);
                g.canvas.line(x, y, x + w, y + h, line);
                g.canvas.line(x + w, y, x, y + h, line);
                Value::Null
            }
            GtqRibbon => {
                let (x, y) = (real(&args[0]), real(&args[1]));
                let label = text(&args[2]).to_string();
                let (bg, white) = (parse_color(text(&args[3]))?, crate::gui::ui_color("#ffffff")?);
                let tw = self.fonts.width(&label).unwrap_or(0) as f64;
                let (w, h) = (tw + 16.0, 22.0);
                let g = self.graphics.as_mut().ok_or_else(|| NO_WINDOW.to_string())?;
                g.canvas.rect(x, y, w, h, bg);
                g.canvas.line(x + w, y, x + w + 8.0, y + h / 2.0, bg);
                g.canvas.line(x + w + 8.0, y + h / 2.0, x + w, y + h, bg);
                self.fonts.draw(&mut g.canvas, x + 8.0, y + 5.0, &label, white)?;
                Value::Null
            }
            GtqNote => {
                let (x, y, w, h) = (real(&args[0]), real(&args[1]), real(&args[2]), real(&args[3]));
                let (bg, fold) = (parse_color(text(&args[4]))?, crate::gui::ui_color("#1f2937")?);
                let g = self.graphics.as_mut().ok_or_else(|| NO_WINDOW.to_string())?;
                g.canvas.rect(x, y, w, h, bg);
                g.canvas.line(x + w - 14.0, y + h, x + w, y + h - 14.0, fold);
                Value::Null
            }
            GtqBar => {
                let (x, y, w, h) = (real(&args[0]), real(&args[1]), real(&args[2]), real(&args[3]));
                let c = parse_color(text(&args[4]))?;
                self.window()?.canvas.rect(x, y, w, h, c);
                Value::Null
            }

            // ---- gtq batch G: interactive widgets ----
            GtqIconButton => {
                let (x, y, size) = (real(&args[0]), real(&args[1]), real(&args[2]));
                let icon = text(&args[3]).to_string();
                let bx = size + 12.0;
                let (hover, down) = {
                    let g = self.graphics.as_ref().ok_or_else(|| NO_WINDOW.to_string())?;
                    let (mx, my) = g.mouse();
                    let (mx, my) = (mx as f64, my as f64);
                    (mx >= x && mx <= x + bx && my >= y && my <= y + bx, g.click())
                };
                let clicked = hover && down && !self.prev_down;
                let (bg, fg) = (crate::gui::ui_color(if hover { "#334155" } else { "#1e293b" })?, crate::gui::ui_color("#e2e8f0")?);
                let g = self.graphics.as_mut().ok_or_else(|| NO_WINDOW.to_string())?;
                g.canvas.rect(x, y, bx, bx, bg);
                draw_icon(&mut g.canvas, &icon, x + 6.0, y + 6.0, size, fg);
                Value::Bool(clicked)
            }
            GtqLink => {
                let (x, y) = (real(&args[0]), real(&args[1]));
                let label = text(&args[2]).to_string();
                let tw = self.fonts.width(&label).unwrap_or(0) as f64;
                let (hover, down) = {
                    let g = self.graphics.as_ref().ok_or_else(|| NO_WINDOW.to_string())?;
                    let (mx, my) = g.mouse();
                    let (mx, my) = (mx as f64, my as f64);
                    (mx >= x && mx <= x + tw && my >= y && my <= y + 16.0, g.click())
                };
                let clicked = hover && down && !self.prev_down;
                let col = crate::gui::ui_color(if hover { "#93c5fd" } else { "#60a5fa" })?;
                let g = self.graphics.as_mut().ok_or_else(|| NO_WINDOW.to_string())?;
                self.fonts.draw(&mut g.canvas, x, y, &label, col)?;
                g.canvas.line(x, y + 15.0, x + tw, y + 15.0, col);
                Value::Bool(clicked)
            }
            GtqSwitch => {
                let (x, y) = (real(&args[0]), real(&args[1]));
                let on = matches!(&args[2], Value::Bool(true));
                let (w, h) = (40.0, 18.0);
                let (hover, down) = {
                    let g = self.graphics.as_ref().ok_or_else(|| NO_WINDOW.to_string())?;
                    let (mx, my) = g.mouse();
                    let (mx, my) = (mx as f64, my as f64);
                    (mx >= x && mx <= x + w && my >= y && my <= y + h, g.click())
                };
                let new_on = if hover && down && !self.prev_down { !on } else { on };
                let (track, knob) =
                    (crate::gui::ui_color(if new_on { "#22c55e" } else { "#4a5568" })?, crate::gui::ui_color("#f8fafc")?);
                let g = self.graphics.as_mut().ok_or_else(|| NO_WINDOW.to_string())?;
                g.canvas.rect(x, y, w, h, track);
                let kx = if new_on { x + w - h / 2.0 - 2.0 } else { x + h / 2.0 + 2.0 };
                g.canvas.circle(kx, y + h / 2.0, h / 2.0 - 2.0, knob);
                Value::Bool(new_on)
            }
            GtqStepper => {
                let (x, y, val, minv, maxv) =
                    (real(&args[0]), real(&args[1]), int(&args[2]), int(&args[3]), int(&args[4]));
                let (bw, fw, h) = (22.0, 44.0, 24.0);
                let (mx, my, down) = {
                    let g = self.graphics.as_ref().ok_or_else(|| NO_WINDOW.to_string())?;
                    let (a, b) = g.mouse();
                    (a as f64, b as f64, g.click())
                };
                let edge = down && !self.prev_down;
                let over = |bx: f64| mx >= bx && mx <= bx + bw && my >= y && my <= y + h;
                let mut v = val;
                if edge && over(x) {
                    v = (v - 1).max(minv);
                }
                if edge && over(x + bw + fw) {
                    v = (v + 1).min(maxv);
                }
                let (btn, box_c, white) =
                    (crate::gui::ui_color("#4a5568")?, crate::gui::ui_color("#1f2937")?, crate::gui::ui_color("#e2e8f0")?);
                let txt = v.to_string();
                let g = self.graphics.as_mut().ok_or_else(|| NO_WINDOW.to_string())?;
                g.canvas.rect(x, y, bw, h, btn);
                g.canvas.rect(x + bw, y, fw, h, box_c);
                g.canvas.rect(x + bw + fw, y, bw, h, btn);
                self.fonts.draw(&mut g.canvas, x + 8.0, y + 4.0, "-", white)?;
                self.fonts.draw(&mut g.canvas, x + bw + fw + 7.0, y + 4.0, "+", white)?;
                self.fonts.draw(&mut g.canvas, x + bw + 10.0, y + 4.0, &txt, white)?;
                Value::Int(v)
            }
            GtqSegmented | GtqTabs => {
                let is_tabs = matches!(b, GtqTabs);
                let (x, y, w) = (real(&args[0]), real(&args[1]), real(&args[2]));
                let opts: Vec<String> = text(&args[3]).split(',').map(|s| s.trim().to_string()).collect();
                let n = opts.len().max(1);
                let idx = int(&args[4]).rem_euclid(n as i64) as usize;
                let h = if is_tabs { 30.0 } else { 28.0 };
                let seg = w / n as f64;
                let (mx, my, down) = {
                    let g = self.graphics.as_ref().ok_or_else(|| NO_WINDOW.to_string())?;
                    let (a, b) = g.mouse();
                    (a as f64, b as f64, g.click())
                };
                let edge = down && !self.prev_down;
                let mut new_idx = idx;
                if edge && my >= y && my <= y + h && mx >= x && mx <= x + w {
                    new_idx = (((mx - x) / seg).floor() as usize).min(n - 1);
                }
                let widths: Vec<f64> = opts.iter().map(|o| self.fonts.width(o).unwrap_or(0) as f64).collect();
                let (bg, sel, white, dim, line) = (
                    crate::gui::ui_color("#1e293b")?,
                    crate::gui::ui_color("#3b82f6")?,
                    crate::gui::ui_color("#e2e8f0")?,
                    crate::gui::ui_color("#94a3b8")?,
                    crate::gui::ui_color("#334155")?,
                );
                let g = self.graphics.as_mut().ok_or_else(|| NO_WINDOW.to_string())?;
                if is_tabs {
                    g.canvas.line(x, y + h, x + w, y + h, line);
                } else {
                    g.canvas.rect(x, y, w, h, bg);
                }
                for i in 0..n {
                    let sx = x + i as f64 * seg;
                    if is_tabs {
                        if i == new_idx {
                            g.canvas.rect(sx + 8.0, y + h - 3.0, seg - 16.0, 3.0, sel);
                        }
                    } else {
                        if i == new_idx {
                            g.canvas.rect(sx, y, seg, h, sel);
                        }
                        if i > 0 {
                            g.canvas.line(sx, y, sx, y + h, line);
                        }
                    }
                }
                for i in 0..n {
                    let sx = x + i as f64 * seg;
                    let col = if is_tabs && i != new_idx { dim } else { white };
                    self.fonts.draw(&mut g.canvas, sx + (seg - widths[i]) / 2.0, y + 7.0, &opts[i], col)?;
                }
                Value::Int(new_idx as i64)
            }
            GtqNumberbox => {
                let (x, y, w) = (real(&args[0]), real(&args[1]), real(&args[2]));
                let cur = real(&args[3]);
                let (hover, down) = {
                    let g = self.graphics.as_ref().ok_or_else(|| NO_WINDOW.to_string())?;
                    let (mx, my) = g.mouse();
                    let (mx, my) = (mx as f64, my as f64);
                    (mx >= x && mx <= x + w && my >= y && my <= y + 26.0, g.click())
                };
                let mut v = cur;
                if hover && down && !self.prev_down {
                    if let Ok(s) = dialogs::ask(&format!("New number (was {})", crate::vm::format_real(cur))) {
                        if let Ok(parsed) = s.trim().replace(',', ".").parse::<f64>() {
                            v = parsed;
                        }
                    }
                }
                let (bg, border, white) = (
                    crate::gui::ui_color("#1f2937")?,
                    crate::gui::ui_color(if hover { "#60a5fa" } else { "#475569" })?,
                    crate::gui::ui_color("#e2e8f0")?,
                );
                let txt = crate::vm::format_real(v);
                let g = self.graphics.as_mut().ok_or_else(|| NO_WINDOW.to_string())?;
                g.canvas.rect(x, y, w, 26.0, bg);
                g.canvas.line(x, y, x + w, y, border);
                g.canvas.line(x, y + 26.0, x + w, y + 26.0, border);
                g.canvas.line(x, y, x, y + 26.0, border);
                g.canvas.line(x + w, y, x + w, y + 26.0, border);
                self.fonts.draw(&mut g.canvas, x + 8.0, y + 7.0, &txt, white)?;
                Value::Real(v)
            }
            GtqListItem => {
                let (x, y, w) = (real(&args[0]), real(&args[1]), real(&args[2]));
                let label = text(&args[3]).to_string();
                let selected = matches!(&args[4], Value::Bool(true));
                let h = 30.0;
                let (hover, down) = {
                    let g = self.graphics.as_ref().ok_or_else(|| NO_WINDOW.to_string())?;
                    let (mx, my) = g.mouse();
                    let (mx, my) = (mx as f64, my as f64);
                    (mx >= x && mx <= x + w && my >= y && my <= y + h, g.click())
                };
                let clicked = hover && down && !self.prev_down;
                let bg = crate::gui::ui_color(if selected {
                    "#334155"
                } else if hover {
                    "#1e293b"
                } else {
                    "#0f172a"
                })?;
                let white = crate::gui::ui_color("#e2e8f0")?;
                let g = self.graphics.as_mut().ok_or_else(|| NO_WINDOW.to_string())?;
                g.canvas.rect(x, y, w, h, bg);
                self.fonts.draw(&mut g.canvas, x + 10.0, y + 8.0, &label, white)?;
                Value::Bool(clicked)
            }
            GtqMenuItem => {
                let (x, y, w) = (real(&args[0]), real(&args[1]), real(&args[2]));
                let label = text(&args[3]).to_string();
                let h = 28.0;
                let (hover, down) = {
                    let g = self.graphics.as_ref().ok_or_else(|| NO_WINDOW.to_string())?;
                    let (mx, my) = g.mouse();
                    let (mx, my) = (mx as f64, my as f64);
                    (mx >= x && mx <= x + w && my >= y && my <= y + h, g.click())
                };
                let clicked = hover && down && !self.prev_down;
                let (bg, white) = (crate::gui::ui_color(if hover { "#334155" } else { "#1e293b" })?, crate::gui::ui_color("#e2e8f0")?);
                let g = self.graphics.as_mut().ok_or_else(|| NO_WINDOW.to_string())?;
                g.canvas.rect(x, y, w, h, bg);
                self.fonts.draw(&mut g.canvas, x + 10.0, y + 7.0, &label, white)?;
                Value::Bool(clicked)
            }
            GtqAccordion => {
                let (x, y, w) = (real(&args[0]), real(&args[1]), real(&args[2]));
                let title = text(&args[3]).to_string();
                let open = matches!(&args[4], Value::Bool(true));
                let h = 32.0;
                let (hover, down) = {
                    let g = self.graphics.as_ref().ok_or_else(|| NO_WINDOW.to_string())?;
                    let (mx, my) = g.mouse();
                    let (mx, my) = (mx as f64, my as f64);
                    (mx >= x && mx <= x + w && my >= y && my <= y + h, g.click())
                };
                let new_open = if hover && down && !self.prev_down { !open } else { open };
                let (bg, white) = (crate::gui::ui_color(if hover { "#1e293b" } else { "#172033" })?, crate::gui::ui_color("#e2e8f0")?);
                let g = self.graphics.as_mut().ok_or_else(|| NO_WINDOW.to_string())?;
                g.canvas.rect(x, y, w, h, bg);
                draw_icon(&mut g.canvas, if new_open { "chevron_down" } else { "chevron_right" }, x + 8.0, y + 8.0, 16.0, white);
                self.fonts.draw(&mut g.canvas, x + 32.0, y + 9.0, &title, white)?;
                Value::Bool(new_open)
            }
            GtqRating => {
                let (x, y, val) = (real(&args[0]), real(&args[1]), int(&args[2]));
                let size = 22.0;
                let (mx, my, down) = {
                    let g = self.graphics.as_ref().ok_or_else(|| NO_WINDOW.to_string())?;
                    let (a, b) = g.mouse();
                    (a as f64, b as f64, g.click())
                };
                let mut v = val;
                if down && !self.prev_down && my >= y && my <= y + size && mx >= x && mx < x + 5.0 * size {
                    v = (((mx - x) / size).floor() as i64 + 1).clamp(1, 5);
                }
                let (on, off) = (crate::gui::ui_color("#fbbf24")?, crate::gui::ui_color("#475569")?);
                let g = self.graphics.as_mut().ok_or_else(|| NO_WINDOW.to_string())?;
                for i in 0..5 {
                    let col = if (i as i64) < v { on } else { off };
                    draw_icon(&mut g.canvas, "star", x + i as f64 * size, y, size - 2.0, col);
                }
                Value::Int(v)
            }
            GtqColorSwatch => {
                let (x, y, size) = (real(&args[0]), real(&args[1]), real(&args[2]));
                let (hover, down) = {
                    let g = self.graphics.as_ref().ok_or_else(|| NO_WINDOW.to_string())?;
                    let (mx, my) = g.mouse();
                    let (mx, my) = (mx as f64, my as f64);
                    (mx >= x && mx <= x + size && my >= y && my <= y + size, g.click())
                };
                let clicked = hover && down && !self.prev_down;
                let c = parse_color(text(&args[3]))?;
                let border = crate::gui::ui_color(if hover { "#ffffff" } else { "#475569" })?;
                let g = self.graphics.as_mut().ok_or_else(|| NO_WINDOW.to_string())?;
                g.canvas.rect(x, y, size, size, c);
                g.canvas.line(x, y, x + size, y, border);
                g.canvas.line(x, y + size, x + size, y + size, border);
                g.canvas.line(x, y, x, y + size, border);
                g.canvas.line(x + size, y, x + size, y + size, border);
                Value::Bool(clicked)
            }
            GtqChipClose => {
                let (x, y) = (real(&args[0]), real(&args[1]));
                let label = text(&args[2]).to_string();
                let bg = parse_color(text(&args[3]))?;
                let white = crate::gui::ui_color("#ffffff")?;
                let tw = self.fonts.width(&label).unwrap_or(0) as f64;
                let (w, h) = (tw + 34.0, 22.0);
                let (mxf, myf, down) = {
                    let g = self.graphics.as_ref().ok_or_else(|| NO_WINDOW.to_string())?;
                    let (a, b) = g.mouse();
                    (a as f64, b as f64, g.click())
                };
                let x_clicked =
                    down && !self.prev_down && mxf >= x + w - 22.0 && mxf <= x + w && myf >= y && myf <= y + h;
                let g = self.graphics.as_mut().ok_or_else(|| NO_WINDOW.to_string())?;
                g.canvas.rect(x, y, w, h, bg);
                self.fonts.draw(&mut g.canvas, x + 9.0, y + 5.0, &label, white)?;
                draw_icon(&mut g.canvas, "close", x + w - 20.0, y + 3.0, 16.0, white);
                Value::Bool(x_clicked)
            }
            GtqFab => {
                let (x, y, r) = (real(&args[0]), real(&args[1]), real(&args[2]));
                let icon = text(&args[3]).to_string();
                let (hover, down) = {
                    let g = self.graphics.as_ref().ok_or_else(|| NO_WINDOW.to_string())?;
                    let (mx, my) = g.mouse();
                    let (dx, dy) = (mx as f64 - (x + r), my as f64 - (y + r));
                    ((dx * dx + dy * dy).sqrt() <= r, g.click())
                };
                let clicked = hover && down && !self.prev_down;
                let (bg, fg) = (crate::gui::ui_color(if hover { "#2563eb" } else { "#3b82f6" })?, crate::gui::ui_color("#ffffff")?);
                let g = self.graphics.as_mut().ok_or_else(|| NO_WINDOW.to_string())?;
                g.canvas.circle(x + r, y + r, r, bg);
                draw_icon(&mut g.canvas, &icon, x + r * 0.5, y + r * 0.5, r, fg);
                Value::Bool(clicked)
            }
            GtqPagination => {
                let (x, y, pages, current) = (real(&args[0]), real(&args[1]), int(&args[2]), int(&args[3]));
                let cell = 28.0;
                let (mx, my, down) = {
                    let g = self.graphics.as_ref().ok_or_else(|| NO_WINDOW.to_string())?;
                    let (a, b) = g.mouse();
                    (a as f64, b as f64, g.click())
                };
                let mut cur = current;
                if down && !self.prev_down && my >= y && my <= y + cell && mx >= x && mx < x + pages as f64 * cell {
                    cur = (((mx - x) / cell).floor() as i64 + 1).clamp(1, pages.max(1));
                }
                let (sel, bg, white) = (crate::gui::ui_color("#3b82f6")?, crate::gui::ui_color("#1e293b")?, crate::gui::ui_color("#e2e8f0")?);
                let g = self.graphics.as_mut().ok_or_else(|| NO_WINDOW.to_string())?;
                for i in 1..=pages {
                    let sx = x + (i - 1) as f64 * cell;
                    g.canvas.rect(sx, y, cell - 2.0, cell, if i == cur { sel } else { bg });
                }
                for i in 1..=pages {
                    let sx = x + (i - 1) as f64 * cell;
                    let s = i.to_string();
                    let tw = self.fonts.width(&s).unwrap_or(0) as f64;
                    self.fonts.draw(&mut g.canvas, sx + (cell - tw) / 2.0, y + 8.0, &s, white)?;
                }
                Value::Int(cur)
            }
            GtqButtonPrimary => {
                let (x, y, w, h) = (real(&args[0]), real(&args[1]), real(&args[2]), real(&args[3]));
                let label = text(&args[4]).to_string();
                let base = parse_color(text(&args[5]))?;
                let (hover, down) = {
                    let g = self.graphics.as_ref().ok_or_else(|| NO_WINDOW.to_string())?;
                    let (mx, my) = g.mouse();
                    let (mx, my) = (mx as f64, my as f64);
                    (mx >= x && mx <= x + w && my >= y && my <= y + h, g.click())
                };
                let pressed = hover && down && !self.prev_down;
                let white = crate::gui::ui_color("#ffffff")?;
                let hi = crate::gui::ui_color("#bfdbfe")?;
                let tw = self.fonts.width(&label).unwrap_or(0) as f64;
                let g = self.graphics.as_mut().ok_or_else(|| NO_WINDOW.to_string())?;
                g.canvas.rect(x, y, w, h, base);
                if hover {
                    g.canvas.rect(x, y, w, 2.0, hi);
                }
                let fh = self.fonts.height();
                self.fonts.draw(&mut g.canvas, (x + (w - tw) / 2.0).max(x + 2.0), y + (h - fh) / 2.0, &label, white)?;
                Value::Bool(pressed)
            }
            GtqButtonGhost => {
                let (x, y, w, h) = (real(&args[0]), real(&args[1]), real(&args[2]), real(&args[3]));
                let label = text(&args[4]).to_string();
                let (hover, down) = {
                    let g = self.graphics.as_ref().ok_or_else(|| NO_WINDOW.to_string())?;
                    let (mx, my) = g.mouse();
                    let (mx, my) = (mx as f64, my as f64);
                    (mx >= x && mx <= x + w && my >= y && my <= y + h, g.click())
                };
                let pressed = hover && down && !self.prev_down;
                let (border, txtc, hoverbg) =
                    (crate::gui::ui_color("#60a5fa")?, crate::gui::ui_color("#93c5fd")?, crate::gui::ui_color("#1e293b")?);
                let tw = self.fonts.width(&label).unwrap_or(0) as f64;
                let g = self.graphics.as_mut().ok_or_else(|| NO_WINDOW.to_string())?;
                if hover {
                    g.canvas.rect(x, y, w, h, hoverbg);
                }
                g.canvas.line(x, y, x + w, y, border);
                g.canvas.line(x, y + h, x + w, y + h, border);
                g.canvas.line(x, y, x, y + h, border);
                g.canvas.line(x + w, y, x + w, y + h, border);
                let fh = self.fonts.height();
                self.fonts.draw(&mut g.canvas, (x + (w - tw) / 2.0).max(x + 2.0), y + (h - fh) / 2.0, &label, txtc)?;
                Value::Bool(pressed)
            }
            GtqKnob => {
                let (x, y, r, val, lo, hi) =
                    (real(&args[0]), real(&args[1]), real(&args[2]), real(&args[3]), real(&args[4]), real(&args[5]));
                let (cx, cy) = (x + r, y + r);
                let (hover, down, ang) = {
                    let g = self.graphics.as_ref().ok_or_else(|| NO_WINDOW.to_string())?;
                    let (mx, my) = g.mouse();
                    let (dx, dy) = (mx as f64 - cx, my as f64 - cy);
                    ((dx * dx + dy * dy).sqrt() <= r + 4.0, g.click(), dy.atan2(dx))
                };
                let mut v = val;
                if hover && down && hi > lo {
                    let mut d = (ang.to_degrees() - 135.0).rem_euclid(360.0);
                    if d > 270.0 {
                        d = if d > 315.0 { 0.0 } else { 270.0 };
                    }
                    v = lo + (d / 270.0) * (hi - lo);
                }
                let t = if hi > lo { ((v - lo) / (hi - lo)).clamp(0.0, 1.0) } else { 0.0 };
                let (body, fg) = (crate::gui::ui_color("#1e293b")?, crate::gui::ui_color("#60a5fa")?);
                let g = self.graphics.as_mut().ok_or_else(|| NO_WINDOW.to_string())?;
                g.canvas.circle(cx, cy, r, body);
                let ind = (135.0 + t * 270.0).to_radians();
                g.canvas.line(cx, cy, cx + r * 0.8 * ind.cos(), cy + r * 0.8 * ind.sin(), fg);
                Value::Real(v)
            }
            GtqScrollbarV => {
                let (x, y, h, val, maxv) =
                    (real(&args[0]), real(&args[1]), real(&args[2]), real(&args[3]), real(&args[4]));
                let w = 10.0;
                let (hover, down, myf) = {
                    let g = self.graphics.as_ref().ok_or_else(|| NO_WINDOW.to_string())?;
                    let (mx, my) = g.mouse();
                    let (mx, my) = (mx as f64, my as f64);
                    (mx >= x && mx <= x + w && my >= y && my <= y + h, g.click(), my)
                };
                let mut v = val;
                if hover && down && maxv > 0.0 && h > 0.0 {
                    v = ((myf - y) / h).clamp(0.0, 1.0) * maxv;
                }
                let (track, thumb) = (crate::gui::ui_color("#1e293b")?, crate::gui::ui_color("#475569")?);
                let t = if maxv > 0.0 { (v / maxv).clamp(0.0, 1.0) } else { 0.0 };
                let thumb_h = (h * 0.2).max(20.0);
                let ty = y + t * (h - thumb_h);
                let g = self.graphics.as_mut().ok_or_else(|| NO_WINDOW.to_string())?;
                g.canvas.rect(x, y, w, h, track);
                g.canvas.rect(x, ty, w, thumb_h, thumb);
                Value::Real(v)
            }
            GtqDropdown => {
                let (x, y, w) = (real(&args[0]), real(&args[1]), real(&args[2]));
                let opts: Vec<String> = text(&args[3]).split(',').map(|s| s.trim().to_string()).collect();
                let n = opts.len().max(1);
                let idx = int(&args[4]).rem_euclid(n as i64) as usize;
                let h = 28.0;
                let (hover, down) = {
                    let g = self.graphics.as_ref().ok_or_else(|| NO_WINDOW.to_string())?;
                    let (mx, my) = g.mouse();
                    let (mx, my) = (mx as f64, my as f64);
                    (mx >= x && mx <= x + w && my >= y && my <= y + h, g.click())
                };
                let new_idx = if hover && down && !self.prev_down { (idx + 1) % n } else { idx };
                let (bg, white) = (crate::gui::ui_color(if hover { "#334155" } else { "#1e293b" })?, crate::gui::ui_color("#e2e8f0")?);
                let shown = opts.get(new_idx).cloned().unwrap_or_default();
                let g = self.graphics.as_mut().ok_or_else(|| NO_WINDOW.to_string())?;
                g.canvas.rect(x, y, w, h, bg);
                self.fonts.draw(&mut g.canvas, x + 8.0, y + 6.0, &shown, white)?;
                draw_icon(&mut g.canvas, "chevron_down", x + w - 22.0, y + 6.0, 16.0, white);
                Value::Int(new_idx as i64)
            }
            GtqCheckboxCard => {
                let (x, y, w) = (real(&args[0]), real(&args[1]), real(&args[2]));
                let label = text(&args[3]).to_string();
                let checked = matches!(&args[4], Value::Bool(true));
                let h = 36.0;
                let (hover, down) = {
                    let g = self.graphics.as_ref().ok_or_else(|| NO_WINDOW.to_string())?;
                    let (mx, my) = g.mouse();
                    let (mx, my) = (mx as f64, my as f64);
                    (mx >= x && mx <= x + w && my >= y && my <= y + h, g.click())
                };
                let new = if hover && down && !self.prev_down { !checked } else { checked };
                let bg = crate::gui::ui_color(if new {
                    "#1e3a5f"
                } else if hover {
                    "#1e293b"
                } else {
                    "#172033"
                })?;
                let (border, white, mark) =
                    (crate::gui::ui_color(if new { "#3b82f6" } else { "#334155" })?, crate::gui::ui_color("#e2e8f0")?, crate::gui::ui_color("#22c55e")?);
                let g = self.graphics.as_mut().ok_or_else(|| NO_WINDOW.to_string())?;
                g.canvas.rect(x, y, w, h, bg);
                g.canvas.line(x, y, x + w, y, border);
                g.canvas.line(x, y + h, x + w, y + h, border);
                g.canvas.line(x, y, x, y + h, border);
                g.canvas.line(x + w, y, x + w, y + h, border);
                g.canvas.rect(x + 10.0, y + 11.0, 14.0, 14.0, border);
                if new {
                    draw_icon(&mut g.canvas, "check", x + 10.0, y + 11.0, 14.0, mark);
                }
                self.fonts.draw(&mut g.canvas, x + 34.0, y + 11.0, &label, white)?;
                Value::Bool(new)
            }
            GtqToggleIcon => {
                let (x, y, size) = (real(&args[0]), real(&args[1]), real(&args[2]));
                let icon = text(&args[3]).to_string();
                let on = matches!(&args[4], Value::Bool(true));
                let bx = size + 12.0;
                let (hover, down) = {
                    let g = self.graphics.as_ref().ok_or_else(|| NO_WINDOW.to_string())?;
                    let (mx, my) = g.mouse();
                    let (mx, my) = (mx as f64, my as f64);
                    (mx >= x && mx <= x + bx && my >= y && my <= y + bx, g.click())
                };
                let new = if hover && down && !self.prev_down { !on } else { on };
                let bg = crate::gui::ui_color(if new {
                    "#3b82f6"
                } else if hover {
                    "#334155"
                } else {
                    "#1e293b"
                })?;
                let fg = crate::gui::ui_color(if new { "#ffffff" } else { "#94a3b8" })?;
                let g = self.graphics.as_mut().ok_or_else(|| NO_WINDOW.to_string())?;
                g.canvas.rect(x, y, bx, bx, bg);
                draw_icon(&mut g.canvas, &icon, x + 6.0, y + 6.0, size, fg);
                Value::Bool(new)
            }
            GtqTextButton => {
                let (x, y) = (real(&args[0]), real(&args[1]));
                let label = text(&args[2]).to_string();
                let base = parse_color(text(&args[3]))?;
                let tw = self.fonts.width(&label).unwrap_or(0) as f64;
                let (hover, down) = {
                    let g = self.graphics.as_ref().ok_or_else(|| NO_WINDOW.to_string())?;
                    let (mx, my) = g.mouse();
                    let (mx, my) = (mx as f64, my as f64);
                    (mx >= x && mx <= x + tw && my >= y && my <= y + 18.0, g.click())
                };
                let clicked = hover && down && !self.prev_down;
                let g = self.graphics.as_mut().ok_or_else(|| NO_WINDOW.to_string())?;
                self.fonts.draw(&mut g.canvas, x, y, &label, base)?;
                if hover {
                    g.canvas.line(x, y + 16.0, x + tw, y + 16.0, base);
                }
                Value::Bool(clicked)
            }
            GtqSliderMini => {
                let (x, y, w, val) = (real(&args[0]), real(&args[1]), real(&args[2]), real(&args[3]));
                let (hover, down, mxf) = {
                    let g = self.graphics.as_ref().ok_or_else(|| NO_WINDOW.to_string())?;
                    let (mx, my) = g.mouse();
                    let (mx, my) = (mx as f64, my as f64);
                    (my >= y - 6.0 && my <= y + 6.0 && mx >= x && mx <= x + w, g.click(), mx)
                };
                let mut v = val;
                if hover && down && w > 0.0 {
                    v = ((mxf - x) / w).clamp(0.0, 1.0);
                }
                let (track, knob) = (crate::gui::ui_color("#374151")?, crate::gui::ui_color("#60a5fa")?);
                let g = self.graphics.as_mut().ok_or_else(|| NO_WINDOW.to_string())?;
                g.canvas.rect(x, y - 2.0, w, 4.0, track);
                g.canvas.circle(x + v * w, y, 6.0, knob);
                Value::Real(v)
            }
            GtqStepperF => {
                let (x, y, val, step, minv, maxv) =
                    (real(&args[0]), real(&args[1]), real(&args[2]), real(&args[3]), real(&args[4]), real(&args[5]));
                let (bw, fw, h) = (22.0, 60.0, 24.0);
                let (mx, my, down) = {
                    let g = self.graphics.as_ref().ok_or_else(|| NO_WINDOW.to_string())?;
                    let (a, b) = g.mouse();
                    (a as f64, b as f64, g.click())
                };
                let edge = down && !self.prev_down;
                let over = |bx: f64| mx >= bx && mx <= bx + bw && my >= y && my <= y + h;
                let mut v = val;
                if edge && over(x) {
                    v = (v - step).max(minv);
                }
                if edge && over(x + bw + fw) {
                    v = (v + step).min(maxv);
                }
                let (btn, box_c, white) =
                    (crate::gui::ui_color("#4a5568")?, crate::gui::ui_color("#1f2937")?, crate::gui::ui_color("#e2e8f0")?);
                let txt = crate::vm::format_real(v);
                let g = self.graphics.as_mut().ok_or_else(|| NO_WINDOW.to_string())?;
                g.canvas.rect(x, y, bw, h, btn);
                g.canvas.rect(x + bw, y, fw, h, box_c);
                g.canvas.rect(x + bw + fw, y, bw, h, btn);
                self.fonts.draw(&mut g.canvas, x + 8.0, y + 4.0, "-", white)?;
                self.fonts.draw(&mut g.canvas, x + bw + fw + 7.0, y + 4.0, "+", white)?;
                self.fonts.draw(&mut g.canvas, x + bw + 8.0, y + 4.0, &txt, white)?;
                Value::Real(v)
            }
            GtqCloseButton => {
                let (x, y, size) = (real(&args[0]), real(&args[1]), real(&args[2]));
                let (hover, down) = {
                    let g = self.graphics.as_ref().ok_or_else(|| NO_WINDOW.to_string())?;
                    let (mx, my) = g.mouse();
                    let (mx, my) = (mx as f64, my as f64);
                    (mx >= x && mx <= x + size && my >= y && my <= y + size, g.click())
                };
                let clicked = hover && down && !self.prev_down;
                let (bg, fg) = (crate::gui::ui_color(if hover { "#ef4444" } else { "#334155" })?, crate::gui::ui_color("#ffffff")?);
                let g = self.graphics.as_mut().ok_or_else(|| NO_WINDOW.to_string())?;
                g.canvas.rect(x, y, size, size, bg);
                draw_icon(&mut g.canvas, "close", x + size * 0.2, y + size * 0.2, size * 0.6, fg);
                Value::Bool(clicked)
            }

            GtqIcon => {
                let (x, y, sz) = (real(&args[0]), real(&args[1]), real(&args[2]));
                let name = text(&args[3]).to_string();
                let col = parse_color(text(&args[4]))?;
                let g = self.graphics.as_mut().ok_or_else(|| NO_WINDOW.to_string())?;
                draw_icon(&mut g.canvas, &name, x, y, sz, col);
                Value::Null
            }
            GtqIcCheck | GtqIcClose | GtqIcPlus | GtqIcMinus | GtqIcUp | GtqIcDown | GtqIcLeft
            | GtqIcRight | GtqIcChevronUp | GtqIcChevronDown | GtqIcChevronLeft | GtqIcChevronRight
            | GtqIcMenu | GtqIcKebab | GtqIcGear | GtqIcHome | GtqIcSearch | GtqIcHeart | GtqIcStar
            | GtqIcUser | GtqIcBell | GtqIcMail | GtqIcTrash | GtqIcPencil | GtqIcSave | GtqIcFolder
            | GtqIcFile | GtqIcPlay | GtqIcPause | GtqIcStop | GtqIcNext | GtqIcPrev | GtqIcVolume
            | GtqIcMute | GtqIcWifi | GtqIcBattery | GtqIcLock | GtqIcUnlock | GtqIcEye | GtqIcEyeOff
            | GtqIcCalendar | GtqIcClock | GtqIcPin | GtqIcTag | GtqIcFlag | GtqIcBookmark
            | GtqIcDownload | GtqIcUpload | GtqIcRefresh => {
                let name = match b {
                    GtqIcCheck => "check",
                    GtqIcClose => "close",
                    GtqIcPlus => "plus",
                    GtqIcMinus => "minus",
                    GtqIcUp => "up",
                    GtqIcDown => "down",
                    GtqIcLeft => "left",
                    GtqIcRight => "right",
                    GtqIcChevronUp => "chevron_up",
                    GtqIcChevronDown => "chevron_down",
                    GtqIcChevronLeft => "chevron_left",
                    GtqIcChevronRight => "chevron_right",
                    GtqIcMenu => "menu",
                    GtqIcKebab => "kebab",
                    GtqIcGear => "gear",
                    GtqIcHome => "home",
                    GtqIcSearch => "search",
                    GtqIcHeart => "heart",
                    GtqIcStar => "star",
                    GtqIcUser => "user",
                    GtqIcBell => "bell",
                    GtqIcMail => "mail",
                    GtqIcTrash => "trash",
                    GtqIcPencil => "pencil",
                    GtqIcSave => "save",
                    GtqIcFolder => "folder",
                    GtqIcFile => "file",
                    GtqIcPlay => "play",
                    GtqIcPause => "pause",
                    GtqIcStop => "stop",
                    GtqIcNext => "next",
                    GtqIcPrev => "prev",
                    GtqIcVolume => "volume",
                    GtqIcMute => "mute",
                    GtqIcWifi => "wifi",
                    GtqIcBattery => "battery",
                    GtqIcLock => "lock",
                    GtqIcUnlock => "unlock",
                    GtqIcEye => "eye",
                    GtqIcEyeOff => "eye_off",
                    GtqIcCalendar => "calendar",
                    GtqIcClock => "clock",
                    GtqIcPin => "pin",
                    GtqIcTag => "tag",
                    GtqIcFlag => "flag",
                    GtqIcBookmark => "bookmark",
                    GtqIcDownload => "download",
                    GtqIcUpload => "upload",
                    _ => "refresh",
                };
                let (x, y, sz) = (real(&args[0]), real(&args[1]), real(&args[2]));
                let col = parse_color(text(&args[3]))?;
                let g = self.graphics.as_mut().ok_or_else(|| NO_WINDOW.to_string())?;
                draw_icon(&mut g.canvas, name, x, y, sz, col);
                Value::Null
            }
            _ => library::call(b, args)?,
        })
    }

    /// Closes every window (used by `stop`).
    pub fn close_window(&mut self) {
        self.graphics = None;
        self.windows.clear();
        self.current = 0;
    }

    /// At the end of the program an open window keeps showing its last frame
    /// until the user closes it.
    pub fn finish(&mut self) {
        let _ = self.use_window(1);
        if let Some(g) = self.graphics.as_mut() {
            g.keep_open();
        }
    }
}
