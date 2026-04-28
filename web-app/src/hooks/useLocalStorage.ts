import { useState, useEffect } from 'react';

export function useLocalStorage<T>(key: string, initialValue: T): [T, (value: T | ((val: T) => T)) => void] {
  // State to store our value
  const [storedValue, setStoredValue] = useState<T>(initialValue);

  // Load from localStorage after mount (to avoid SSR issues)
  useEffect(() => {
    if (typeof window === 'undefined') return;
    
    try {
      const item = window.localStorage.getItem(key);
      if (item) {
        setStoredValue(JSON.parse(item));
      }
    } catch (error) {
      console.warn(`Error reading localStorage key "${key}":`, error);
    }
  }, [key]);

  // Return a wrapped version of useState's setter function that persists to localStorage
  const setValue = (value: T | ((val: T) => T)) => {
    try {
      // Allow value to be a function so we have same API as useState
      const valueToStore = value instanceof Function ? value(storedValue) : value;
      setStoredValue(valueToStore);
      
      if (typeof window !== 'undefined') {
        window.localStorage.setItem(key, JSON.stringify(valueToStore));
      }
    } catch (error) {
      console.warn(`Error setting localStorage key "${key}":`, error);
    }
  };

  return [storedValue, setValue];
}

// Types for user progress tracking
export interface UserProgress {
  lastVisitedAlgorithm: {
    phaseSlug: string;
    algorithmId: string;
    algorithmNumber: number;
    title: string;
  } | null;
  lastStep: number;
  lastTab: 'visualization' | 'code' | 'explanation' | 'rust' | 'playground';
  visitedAlgorithms: number[]; // Algorithm numbers
  lastVisitedAt: string;
}

export const DEFAULT_PROGRESS: UserProgress = {
  lastVisitedAlgorithm: null,
  lastStep: 0,
  lastTab: 'visualization',
  visitedAlgorithms: [],
  lastVisitedAt: new Date().toISOString(),
};

export function useUserProgress() {
  return useLocalStorage<UserProgress>('rust-dsa-progress', DEFAULT_PROGRESS);
}
