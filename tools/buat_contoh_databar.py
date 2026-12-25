#!/usr/bin/env python3
"""Membuat workbook contoh fiktif bilah data (dataBar) untuk kjsheet.

Dua berkas di contoh/:
- databar-contoh.xlsx: bilah gradasi, bilah padat bersumbu tengah dengan warna
  negatif/border sendiri, dan bilah tanpa nilai — semuanya ekstensi Excel 2010
  (x14) seperti yang ditulis Excel, tanpa peringatan saat dibuka.
- databar-peringatan-contoh.xlsx: sama, ditambah set ikon x14 yang belum
  didukung, untuk menunjukkan pemberitahuan kompatibilitas non-modal.

Semua label dan angka fiktif. Jalankan dari akar repo:
    python3 tools/buat_contoh_databar.py
"""
import pathlib
import zipfile

X14 = "http://schemas.microsoft.com/office/spreadsheetml/2009/9/main"
XM = "http://schemas.microsoft.com/office/excel/2006/main"

ROWS = [
    ("Cabang Fiktif A", -40, -30, 15),
    ("Cabang Fiktif B", -15, -10, 35),
    ("Cabang Fiktif C", 0, 0, 50),
    ("Cabang Fiktif D", 25, 20, 65),
    ("Cabang Fiktif E", 60, 45, 85),
    ("Cabang Fiktif F", 100, 70, 100),
]
HEADERS = ["Keterangan", "Bilah gradasi", "Bilah padat (sumbu tengah)", "Bilah tanpa nilai"]


def cell(ref, value, style=0):
    if isinstance(value, str):
        return f'<c r="{ref}" s="{style}" t="inlineStr"><is><t>{value}</t></is></c>'
    return f'<c r="{ref}" s="{style}"><v>{value}</v></c>'


def sheet_xml(with_warning: bool) -> str:
    rows = []
    header = "".join(cell(f"{chr(65 + i)}1", h, 1) for i, h in enumerate(HEADERS))
    rows.append(f'<row r="1" ht="30" customHeight="1">{header}</row>')
    for i, (label, grad, solid, hidden) in enumerate(ROWS):
        r = i + 2
        rows.append(
            f'<row r="{r}" ht="22" customHeight="1">'
            + cell(f"A{r}", label)
            + cell(f"B{r}", grad, 2)
            + cell(f"C{r}", solid, 2)
            + cell(f"D{r}", hidden, 2)
            + "</row>"
        )
    # Tiga aturan bilah data: fallback utama + ekstensi x14 terhubung, persis
    # bentuk yang ditulis Excel 2010 ke atas.
    rules = f"""
  <conditionalFormatting sqref="B2:B7"><cfRule type="dataBar" priority="1"><dataBar><cfvo type="min"/><cfvo type="max"/><color rgb="FF638EC6"/></dataBar><extLst><ext uri="{{B025F937-C7B1-47D3-B67F-A62EFF666E3E}}" xmlns:x14="{X14}"><x14:id>{{00000000-0000-0000-0000-000000000001}}</x14:id></ext></extLst></cfRule></conditionalFormatting>
  <conditionalFormatting sqref="C2:C7"><cfRule type="dataBar" priority="2"><dataBar><cfvo type="min"/><cfvo type="max"/><color rgb="FF70AD47"/></dataBar><extLst><ext uri="{{B025F937-C7B1-47D3-B67F-A62EFF666E3E}}" xmlns:x14="{X14}"><x14:id>{{00000000-0000-0000-0000-000000000002}}</x14:id></ext></extLst></cfRule></conditionalFormatting>
  <conditionalFormatting sqref="D2:D7"><cfRule type="dataBar" priority="3"><dataBar showValue="0"><cfvo type="num" val="0"/><cfvo type="num" val="100"/><color rgb="FFED7D31"/></dataBar><extLst><ext uri="{{B025F937-C7B1-47D3-B67F-A62EFF666E3E}}" xmlns:x14="{X14}"><x14:id>{{00000000-0000-0000-0000-000000000003}}</x14:id></ext></extLst></cfRule></conditionalFormatting>"""
    x14_rules = f"""
    <x14:conditionalFormatting xmlns:xm="{XM}"><x14:cfRule type="dataBar" id="{{00000000-0000-0000-0000-000000000001}}"><x14:dataBar minLength="0" maxLength="100" border="1" gradient="1" negativeBarColorSameAsPositive="0" negativeBarBorderColorSameAsPositive="0" axisPosition="automatic" direction="context"><x14:cfvo type="autoMin"/><x14:cfvo type="autoMax"/><x14:fillColor rgb="FF638EC6"/></x14:dataBar></x14:cfRule><xm:sqref>B2:B7</xm:sqref></x14:conditionalFormatting>
    <x14:conditionalFormatting xmlns:xm="{XM}"><x14:cfRule type="dataBar" id="{{00000000-0000-0000-0000-000000000002}}"><x14:dataBar minLength="0" maxLength="100" border="1" gradient="0" negativeBarColorSameAsPositive="0" negativeBarBorderColorSameAsPositive="0" axisPosition="middle" direction="context"><x14:cfvo type="autoMin"/><x14:cfvo type="autoMax"/><x14:fillColor rgb="FF70AD47"/><x14:borderColor rgb="FF375623"/><x14:negativeFillColor rgb="FF7030A0"/><x14:negativeBorderColor rgb="FF3B1F52"/><x14:axisColor rgb="FF404040"/></x14:dataBar></x14:cfRule><xm:sqref>C2:C7</xm:sqref></x14:conditionalFormatting>
    <x14:conditionalFormatting xmlns:xm="{XM}"><x14:cfRule type="dataBar" id="{{00000000-0000-0000-0000-000000000003}}"><x14:dataBar minLength="0" maxLength="100" border="1" gradient="0" negativeBarColorSameAsPositive="1" negativeBarBorderColorSameAsPositive="1" axisPosition="none" direction="context"><x14:cfvo type="num"><xm:f>0</xm:f></x14:cfvo><x14:cfvo type="num"><xm:f>100</xm:f></x14:cfvo><x14:fillColor rgb="FFED7D31"/></x14:dataBar></x14:cfRule><xm:sqref>D2:D7</xm:sqref></x14:conditionalFormatting>"""
    if with_warning:
        # Set ikon khusus x14: belum didukung, jadi membuka berkas ini
        # memunculkan satu pemberitahuan kompatibilitas non-modal.
        x14_rules += f"""
    <x14:conditionalFormatting xmlns:xm="{XM}"><x14:cfRule type="iconSet" priority="4" id="{{00000000-0000-0000-0000-000000000004}}"><x14:iconSet iconSet="3Stars"><x14:cfvo type="percent"><xm:f>0</xm:f></x14:cfvo><x14:cfvo type="percent"><xm:f>33</xm:f></x14:cfvo><x14:cfvo type="percent"><xm:f>67</xm:f></x14:cfvo></x14:iconSet></x14:cfRule><xm:sqref>B2:B7</xm:sqref></x14:conditionalFormatting>"""
    return f"""<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" xmlns:mc="http://schemas.openxmlformats.org/markup-compatibility/2006" mc:Ignorable="x14" xmlns:x14="{X14}">
  <sheetViews><sheetView workbookViewId="0" showGridLines="1"><selection activeCell="A1" sqref="A1"/></sheetView></sheetViews>
  <sheetFormatPr defaultRowHeight="15"/>
  <cols><col min="1" max="1" width="24" customWidth="1"/><col min="2" max="4" width="30" customWidth="1"/></cols>
  <sheetData>{''.join(rows)}</sheetData>{rules}
  <extLst><ext uri="{{78C0D931-6437-407d-A8EE-F0AAD7539E65}}" xmlns:x14="{X14}"><x14:conditionalFormattings>{x14_rules}
  </x14:conditionalFormattings></ext></extLst>
</worksheet>
"""


STYLES = """<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<styleSheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main">
  <fonts count="2"><font><sz val="11"/><name val="Calibri"/></font><font><b/><sz val="11"/><color rgb="FFFFFFFF"/><name val="Calibri"/></font></fonts>
  <fills count="3"><fill><patternFill patternType="none"/></fill><fill><patternFill patternType="gray125"/></fill><fill><patternFill patternType="solid"><fgColor rgb="FF1F3864"/><bgColor rgb="FF1F3864"/></patternFill></fill></fills>
  <borders count="1"><border><left/><right/><top/><bottom/><diagonal/></border></borders>
  <cellStyleXfs count="1"><xf numFmtId="0" fontId="0" fillId="0" borderId="0"/></cellStyleXfs>
  <cellXfs count="3">
    <xf numFmtId="0" fontId="0" fillId="0" borderId="0" xfId="0"/>
    <xf numFmtId="0" fontId="1" fillId="2" borderId="0" xfId="0" applyFont="1" applyFill="1"><alignment horizontal="center" vertical="center" wrapText="1"/></xf>
    <xf numFmtId="0" fontId="0" fillId="0" borderId="0" xfId="0"><alignment vertical="center"/></xf>
  </cellXfs>
  <cellStyles count="1"><cellStyle name="Normal" xfId="0" builtinId="0"/></cellStyles>
</styleSheet>
"""

WORKBOOK = """<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<workbook xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships">
  <workbookPr/>
  <sheets><sheet name="Bilah Data" sheetId="1" r:id="rId1"/></sheets>
</workbook>
"""

CONTENT_TYPES = """<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
  <Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
  <Default Extension="xml" ContentType="application/xml"/>
  <Override PartName="/xl/workbook.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"/>
  <Override PartName="/xl/worksheets/sheet1.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/>
  <Override PartName="/xl/styles.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.styles+xml"/>
</Types>
"""

RELS = """<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="xl/workbook.xml"/>
</Relationships>
"""

WORKBOOK_RELS = """<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet1.xml"/>
  <Relationship Id="rId2" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles" Target="styles.xml"/>
</Relationships>
"""


def write(path: pathlib.Path, with_warning: bool) -> None:
    with zipfile.ZipFile(path, "w", zipfile.ZIP_DEFLATED) as z:
        z.writestr("[Content_Types].xml", CONTENT_TYPES)
        z.writestr("_rels/.rels", RELS)
        z.writestr("xl/workbook.xml", WORKBOOK)
        z.writestr("xl/_rels/workbook.xml.rels", WORKBOOK_RELS)
        z.writestr("xl/styles.xml", STYLES)
        z.writestr("xl/worksheets/sheet1.xml", sheet_xml(with_warning))
    print(f"wrote {path}")


if __name__ == "__main__":
    root = pathlib.Path(__file__).resolve().parent.parent
    write(root / "contoh" / "databar-contoh.xlsx", with_warning=False)
    write(root / "contoh" / "databar-peringatan-contoh.xlsx", with_warning=True)
