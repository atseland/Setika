// Eksamensprofilen i webappen (KR1, docs/eksamensmodus.md «Eksamensprofil»). `?profil=` ved første
// lasting i fanen gjelder hele økten: den festes i fanen (`sessionStorage`), så en omlasting med en
// annen adresse eller uten `?profil=` gir samme profil. En ny fane er en ny økt. Uten profil er
// webappen som før.
import { createSignal } from "solid-js";

const KEY = "setika.profil";

function pinned(): string | null {
  // Skrevet som motoren leser det (`ExamProfile::parse`), så kopiene merkes og finnes likt.
  const asked = new URLSearchParams(location.search).get("profil")?.trim().toLowerCase() ?? null;
  try {
    const kept = sessionStorage.getItem(KEY);
    if (kept !== null) return kept;
    if (asked !== null) sessionStorage.setItem(KEY, asked);
  } catch {
    // Uten `sessionStorage` gjelder adressen.
  }
  return asked;
}

/** Profilnavnet fanen er låst til, slik det står i adressen, eller `null`. */
export const webProfile: string | null = pinned();

/** Motoren avviste profilen (finnes ikke); teksten er feilen. Ingenting kan gjøres før en ny fane. */
export const [profileRefused, setProfileRefused] = createSignal<string>();

/** Samme kandidatnummer, skrevet med eller uten mellomrom og store bokstaver. */
export const sameCandidate = (a: string, b: string) =>
  a.replace(/\s+/g, "").toLowerCase() === b.replace(/\s+/g, "").toLowerCase();
