# Third-party notices

## windows-sys 0.61.2 and windows-link 0.2.1

Used under the MIT license from [microsoft/windows-rs](https://github.com/microsoft/windows-rs)

```text
    MIT License

    Copyright (c) Microsoft Corporation.

    Permission is hereby granted, free of charge, to any person obtaining a copy
    of this software and associated documentation files (the "Software"), to deal
    in the Software without restriction, including without limitation the rights
    to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
    copies of the Software, and to permit persons to whom the Software is
    furnished to do so, subject to the following conditions:

    The above copyright notice and this permission notice shall be included in all
    copies or substantial portions of the Software.

    THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
    IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
    FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
    AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
    LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
    OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
    SOFTWARE

```

## Reference projects

The locator signature and design research reference xiaonian233/genshin-fps-unlock at `2f5f5e60882eb6c5e64159efe1eb36928e4f29ea` and 34736384/genshin-fps-unlock at `2b85d61dd06f6e11ad86fdd6bd90339f9abc58eb`; no injection payload, C++/C# implementation or third-party scanner was imported

| Reference | Pinned source | License |
| --- | --- | --- |
| xiaonian233/genshin-fps-unlock | [main.cpp](https://github.com/xiaonian233/genshin-fps-unlock/blob/2f5f5e60882eb6c5e64159efe1eb36928e4f29ea/unlockfps/main.cpp) | [MIT](https://github.com/xiaonian233/genshin-fps-unlock/blob/2f5f5e60882eb6c5e64159efe1eb36928e4f29ea/LICENSE) |
| 34736384/genshin-fps-unlock | [dllmain.cpp](https://github.com/34736384/genshin-fps-unlock/blob/2b85d61dd06f6e11ad86fdd6bd90339f9abc58eb/UnlockerStub/dllmain.cpp), [Utils.cpp](https://github.com/34736384/genshin-fps-unlock/blob/2b85d61dd06f6e11ad86fdd6bd90339f9abc58eb/UnlockerStub/Utils.cpp) | [MIT](https://github.com/34736384/genshin-fps-unlock/blob/2b85d61dd06f6e11ad86fdd6bd90339f9abc58eb/LICENSE) |

These reference licenses remain separate from this project's [MPL-2.0 license](LICENSE)

## Additional v1.1.0 references

- xiaonian233/genshin-fps-unlock: [7.3 locator update](https://github.com/xiaonian233/genshin-fps-unlock/commit/91bbb7035d5604849133c1ff8b394cff902be48b), MIT. Reference for the new signature; no shellcode or injection implementation imported.
- 34736384/genshin-fps-unlock: [GameInfo.cs](https://github.com/34736384/genshin-fps-unlock/blob/501d2e73ef2e59a94473dd99c2c2f9c689f19e8a/unlockfps_nc/Model/GameInfo.cs) and [SetupForm.cs](https://github.com/34736384/genshin-fps-unlock/blob/501d2e73ef2e59a94473dd99c2c2f9c689f19e8a/unlockfps_nc/SetupForm.cs), MIT. Reference for launcher registry keys and path discovery; implemented independently in Rust.
