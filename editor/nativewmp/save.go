package nativewmp

import (
 "bytes"
 "fmt"
 "os"
 "path/filepath"
)

// SaveNew writes and validates a complete map in a temporary file before
// publishing a new directory entry. Existing files are never replaced. The
// filesystem must support hard links; unsupported filesystems fail closed.
// This helper does not establish map compatibility: verify must do so.
func SaveNew(path string, data []byte, verify func([]byte) error) error {
 if verify == nil { return fmt.Errorf("missing map verifier") }
 f, err := os.CreateTemp(filepath.Dir(path), ".ot-wmp-*")
 if err != nil { return err }
 tmp := f.Name()
 defer os.Remove(tmp)
 defer f.Close()
 if _, err = f.Write(data); err != nil { return err }
 if err = f.Sync(); err != nil { return err }
 if err = f.Close(); err != nil { return err }
 reread, err := os.ReadFile(tmp)
 if err != nil { return err }
 if !bytes.Equal(reread, data) { return fmt.Errorf("temporary map bytes differ") }
 if err = verify(reread); err != nil { return fmt.Errorf("map verification: %w",err) }
 return os.Link(tmp,path)
}
