// Reference values computed on the oracle's own JRE (written for this project; calibration of Lua VM measurements).
// usage: java Ref classes | case | utf8 FILE | math NAME FILE
import java.io.*;
import java.nio.charset.StandardCharsets;
import java.util.*;
import java.util.function.IntPredicate;

public class Ref {
    static String ranges(IntPredicate p) {
        StringBuilder sb = new StringBuilder();
        int lo = -1, prev = -1;
        for (int i = 0; i <= 65535; i++) {
            if (p.test(i)) { if (lo < 0) lo = i; prev = i; }
            else if (lo >= 0) { sb.append(lo == prev ? "" + lo : lo + "-" + prev).append(' '); lo = -1; }
        }
        if (lo >= 0) sb.append(lo == prev ? "" + lo : lo + "-" + prev).append(' ');
        return sb.toString().trim();
    }
    public static void main(String[] a) throws Exception {
        switch (a[0]) {
            case "classes": {
                Map<String, IntPredicate> m = new LinkedHashMap<>();
                m.put("isLetter", Character::isLetter);
                m.put("isAlphabetic", Character::isAlphabetic);
                m.put("isDigit", Character::isDigit);
                m.put("isLetterOrDigit", Character::isLetterOrDigit);
                m.put("isAlphabeticOrDigit", i -> Character.isAlphabetic(i) || Character.isDigit(i));
                m.put("isLowerCase", Character::isLowerCase);
                m.put("isUpperCase", Character::isUpperCase);
                m.put("isWhitespace", Character::isWhitespace);
                m.put("isSpaceChar", Character::isSpaceChar);
                m.put("isISOControl", Character::isISOControl);
                for (var e : m.entrySet()) System.out.println(e.getKey() + ": " + ranges(e.getValue()));
                break;
            }
            case "case": {
                for (String mode : new String[]{"default", "root", "char"}) {
                    for (String dir : new String[]{"upper", "lower"}) {
                        StringBuilder rows = new StringBuilder(), multi = new StringBuilder();
                        int n = 0, mn = 0;
                        for (int i = 0; i <= 65535; i++) {
                            String s = String.valueOf((char) i), r;
                            if (mode.equals("char")) r = String.valueOf(dir.equals("upper") ? Character.toUpperCase((char) i) : Character.toLowerCase((char) i));
                            else if (mode.equals("root")) r = dir.equals("upper") ? s.toUpperCase(Locale.ROOT) : s.toLowerCase(Locale.ROOT);
                            else r = dir.equals("upper") ? s.toUpperCase() : s.toLowerCase();
                            if (!r.equals(s)) {
                                if (r.length() != 1) { multi.append(i).append(">len=").append(r.length()).append(" [").append(codes(r)).append("] "); mn++; }
                                else { rows.append(i).append(">").append((int) r.charAt(0)).append(' '); n++; }
                            }
                        }
                        System.out.println(mode + " " + dir + " changed=" + n + " multi=" + mn);
                        System.out.println(mode + " " + dir + " rows " + rows.toString().trim());
                        System.out.println(mode + " " + dir + " multirows " + multi.toString().trim());
                    }
                }
                System.out.println("default locale " + Locale.getDefault() + " " + System.getProperty("user.timezone") + " " + java.util.TimeZone.getDefault().getID());
                String[] tests = {"ΑΣ", "Σ", "Aİ", "𐐨", "𐐀", "straße", "ı", "ﬁ"};
                for (String t : tests) System.out.println("T " + codes(t) + " upper=" + codes(t.toUpperCase()) + " lower=" + codes(t.toLowerCase()));
                break;
            }
            case "utf8": {
                // same enumeration as probes/u05_lexer.lua: decode byte sequences with the JRE's own UTF-8 rules
                StringBuilder o = new StringBuilder();
                java.util.function.Function<int[], String> dec = b -> {
                    byte[] by = new byte[b.length];
                    for (int i = 0; i < b.length; i++) by[i] = (byte) b[i];
                    String s = new String(by, StandardCharsets.UTF_8);
                    return s.isEmpty() ? "-" : codes(s).replace(',', ',');
                };
                List<String> r = new ArrayList<>();
                for (int b1 = 0; b1 < 256; b1++) r.add(dec.apply(new int[]{b1}));
                o.append("L1 ").append(String.join(";", r)).append('\n');
                for (int b1 = 0; b1 < 256; b1++) {
                    r = new ArrayList<>();
                    for (int b2 = 0; b2 < 256; b2++) r.add(dec.apply(new int[]{b1, b2}));
                    o.append("L2 ").append(b1).append(' ').append(String.join(";", r)).append('\n');
                }
                int[] thirds = {0, 65, 127, 128, 143, 144, 159, 160, 191, 192, 255};
                for (int b1 = 224; b1 < 240; b1++) for (int b2 = 0; b2 < 256; b2++) {
                    r = new ArrayList<>();
                    for (int b3 : thirds) r.add(dec.apply(new int[]{b1, b2, b3}));
                    o.append("L3 ").append(b1).append(' ').append(b2).append(' ').append(String.join(";", r)).append('\n');
                }
                int[] tail = {65, 128, 191, 192};
                for (int b1 = 240; b1 < 249; b1++) for (int b2 = 0; b2 < 256; b2++) {
                    r = new ArrayList<>();
                    for (int b3 : tail) for (int b4 : tail) r.add(dec.apply(new int[]{b1, b2, b3, b4}));
                    o.append("L4 ").append(b1).append(' ').append(b2).append(' ').append(String.join(";", r)).append('\n');
                }
                int[][] mixes = {{65,195,169,66},{195,169,195,169},{226,130,172,226,130},{240,159,152,128,240,159,152},{195,195,195,169},
                    {226,226,130,172},{240,226,130,172},{240,159,240,159,152,128},{237,160,128,237,176,128},{237,160,128,65},
                    {237,191,191},{238,128,128},{239,191,190},{239,191,191},{239,191,189},{239,187,191,65},{244,143,191,191},
                    {244,144,128,128},{245,128,128,128},{247,191,191,191},{248,128,128,128,128},{252,128,128,128,128,128},
                    {253,191,191,191,191,191},{254},{255},{0,65},{65,0}};
                r = new ArrayList<>();
                for (int[] m : mixes) r.add(dec.apply(m));
                o.append("MIX ").append(String.join(";", r)).append('\n');
                System.out.print(o);
                break;
            }
            case "math": {
                // reads lines "fn x [y]" (numbers in Double.toString form) and prints "fn x [y] | math | strict"
                BufferedReader in = new BufferedReader(new FileReader(a[1]));
                String line;
                while ((line = in.readLine()) != null) {
                    String[] p = line.trim().split(" ");
                    if (p.length < 2) continue;
                    double x = parse(p[1]);
                    double y = p.length > 2 ? parse(p[2]) : 0;
                    String m = apply(p[0], x, y, false), st = apply(p[0], x, y, true);
                    System.out.println(line.trim() + " | " + m + " | " + st);
                }
                break;
            }
            case "reverse": {
                int H = 55357, L = 56832;
                int[][] cases = {{H,L},{L,H},{H},{L},{97,H,L,98},{97,L,H,98},{H,H,L},{H,L,L},{H,97,L},{L,97,H},{H,L,H,L},{L,H,L,H},{55296,56320},{56319,57343},{1,2,3},{0,65535},{233,8364,H,L,122},{H,L,233},{233,L,H,8364}};
                for (int[] c : cases) {
                    StringBuilder sb = new StringBuilder();
                    for (int u : c) sb.append((char) u);
                    String r = sb.reverse().toString();
                    StringBuilder in = new StringBuilder();
                    for (int i = 0; i < c.length; i++) { if (i > 0) in.append(','); in.append(c[i]); }
                    System.out.println("REVERSE " + in + " => " + codes(r));
                }
                break;
            }
            default: System.err.println("unknown mode");
        }
    }
    static double parse(String t) {
        switch (t) { case "inf": return Double.POSITIVE_INFINITY; case "-inf": return Double.NEGATIVE_INFINITY; case "nan": return Double.NaN; default: return Double.parseDouble(t); }
    }
    static String apply(String fn, double x, double y, boolean strict) {
        double r;
        switch (fn) {
            case "sin": r = strict ? StrictMath.sin(x) : Math.sin(x); break;
            case "cos": r = strict ? StrictMath.cos(x) : Math.cos(x); break;
            case "tan": r = strict ? StrictMath.tan(x) : Math.tan(x); break;
            case "asin": r = strict ? StrictMath.asin(x) : Math.asin(x); break;
            case "acos": r = strict ? StrictMath.acos(x) : Math.acos(x); break;
            case "atan": r = strict ? StrictMath.atan(x) : Math.atan(x); break;
            case "atan2": r = strict ? StrictMath.atan2(x, y) : Math.atan2(x, y); break;
            case "sinh": r = strict ? StrictMath.sinh(x) : Math.sinh(x); break;
            case "cosh": r = strict ? StrictMath.cosh(x) : Math.cosh(x); break;
            case "tanh": r = strict ? StrictMath.tanh(x) : Math.tanh(x); break;
            case "exp": r = strict ? StrictMath.exp(x) : Math.exp(x); break;
            case "log": r = strict ? StrictMath.log(x) : Math.log(x); break;
            case "log10": r = strict ? StrictMath.log10(x) : Math.log10(x); break;
            case "sqrt": r = strict ? StrictMath.sqrt(x) : Math.sqrt(x); break;
            case "pow": r = strict ? StrictMath.pow(x, y) : Math.pow(x, y); break;
            case "fmod": r = x % y; break;
            case "floor": r = Math.floor(x); break;
            case "ceil": r = Math.ceil(x); break;
            case "deg": r = Math.toDegrees(x); break;
            case "rad": r = Math.toRadians(x); break;
            case "cbrt": r = strict ? StrictMath.cbrt(x) : Math.cbrt(x); break;
            default: return "?";
        }
        return Double.toString(r);
    }
    static String codes(String s) {
        StringBuilder sb = new StringBuilder();
        for (int i = 0; i < s.length(); i++) { if (i > 0) sb.append(','); sb.append((int) s.charAt(i)); }
        return sb.toString();
    }
}
