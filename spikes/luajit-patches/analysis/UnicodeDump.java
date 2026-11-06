// Dumps the JRE's full case mappings of every code point (written for this project; run on the oracle's own JRE).
// usage: java UnicodeDump FILE_PREFIX   writes FILE_PREFIX.upper.tsv and FILE_PREFIX.lower.tsv: "cp<TAB>cp,cp,..." for the changed ones.
import java.io.*;
import java.util.*;
public class UnicodeDump {
    static String cps(String s) {
        StringBuilder b = new StringBuilder();
        s.codePoints().forEach(c -> { if (b.length() > 0) b.append(','); b.append(c); });
        return b.toString();
    }
    static void dumpRanges(String file, java.util.function.IntPredicate p) throws Exception {
        try (PrintWriter w = new PrintWriter(file)) {
            int lo = -1, prev = -1;
            for (int cp = 0; cp <= 0x10FFFF + 1; cp++) {
                boolean in = cp <= 0x10FFFF && !(cp >= 0xD800 && cp <= 0xDFFF) && p.test(cp);
                if (in) { if (lo < 0) lo = cp; prev = cp; }
                else if (lo >= 0) { w.println(lo + "\t" + prev); lo = -1; }
            }
        }
    }
    public static void main(String[] a) throws Exception {
        try (PrintWriter up = new PrintWriter(a[0] + ".upper.tsv"); PrintWriter lo = new PrintWriter(a[0] + ".lower.tsv")) {
            for (int cp = 0; cp <= 0x10FFFF; cp++) {
                if (cp >= 0xD800 && cp <= 0xDFFF) continue;
                String s = new String(Character.toChars(cp));
                String u = s.toUpperCase(Locale.ROOT), l = s.toLowerCase(Locale.ROOT);
                if (!u.equals(s)) up.println(cp + "\t" + cps(u));
                if (!l.equals(s)) lo.println(cp + "\t" + cps(l));
            }
        }
        dumpRanges(a[0] + ".cased.tsv", cp -> Character.isLowerCase(cp) || Character.isUpperCase(cp) || Character.isTitleCase(cp));
        dumpRanges(a[0] + ".word.tsv", cp -> {
            if (Character.isLetter(cp) || Character.isDigit(cp)) return true;
            int t = Character.getType(cp);
            return t == Character.NON_SPACING_MARK || t == Character.ENCLOSING_MARK || t == Character.COMBINING_SPACING_MARK
                || t == Character.FORMAT || t == Character.LETTER_NUMBER || t == Character.OTHER_NUMBER || t == Character.CONNECTOR_PUNCTUATION;
        });
        // Context cases for the final sigma: string -> lower, as code point lists.
        try (PrintWriter w = new PrintWriter(a[0] + ".sigma.tsv")) {
            String[] bases = {"Α", "ΑΣ", "Σ", "ΑΣΑ", "ΑΣ ", "ΑΣ.", "Α.Σ", "Α'Σ", "ΑΣ'", "ΑΣ'Α",
                "Α Σ", "ΣΑ", " Σ", "ΆΣ", "ΑΣ́", "ΑΣ́Α", "1Σ", "ΑΣΑΣ", "ΑΣΣ", "ΑΣΣΑ",
                "AΣ", "aΣ", "Α·Σ", "Α_Σ", "Α-Σ", "ΑΣ1", "ΑΣ­", "Α­Σ", "𐐀Σ", "Σ𐐀", "ΑΣ𐐀",
                "Α︎Σ", "Α‍Σ", "ΑΣ‍", "Α:Σ", "Α’Σ", "ΑΣ’", "ΑΣ’Α", "Α,Σ", "ΑΣ\nΑ"};
            for (String b : bases) w.println(cps(b) + "\t" + cps(b.toLowerCase(Locale.ROOT)));
        }
    }
}
