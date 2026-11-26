import { useHost } from "../host";

/**
 * Like `useState` for a string filter, stored in `?key=` so a filtered list can be copied or linked
 * to. `allowed` rejects values the page doesn't know (they fall back to `fallback`). Other params
 * are kept, and the default is left out of the URL.
 */
export function useUrlParam<T extends string>(
  key: string,
  fallback: NoInfer<T>,
  allowed: readonly T[],
): [T, (value: T) => void] {
  const { path, search, navigate } = useHost();
  const raw = new URLSearchParams(search).get(key) as T | null;
  const value = raw && allowed.includes(raw) ? raw : fallback;
  const set = (next: T) => {
    const params = new URLSearchParams(search);
    if (next === fallback) params.delete(key);
    else params.set(key, next);
    const query = params.toString();
    navigate(query ? `${path}?${query}` : path, { replace: true });
  };
  return [value, set];
}
