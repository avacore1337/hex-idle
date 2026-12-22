//! Tables on disk, for looking closer with tools such as `DuckDB`.

use std::fs::File;
use std::path::Path;
use std::sync::Arc;

use parquet::basic::{ConvertedType, Repetition, Type as Physical};
use parquet::data_type::{ByteArray, ByteArrayType, DoubleType, Int64Type};
use parquet::errors::Result;
use parquet::file::writer::SerializedFileWriter;
use parquet::schema::types::Type;

pub(crate) enum Column {
    Text(Vec<String>),
    Whole(Vec<i64>),
    Decimal(Vec<f64>),
}

/// All columns must be equally long.
pub(crate) fn write(path: &Path, columns: Vec<(&str, Column)>) -> Result<()> {
    let fields = columns.iter().map(|(name, column)| {
        let (physical, converted) = match column {
            Column::Text(_) => (Physical::BYTE_ARRAY, ConvertedType::UTF8),
            Column::Whole(_) => (Physical::INT64, ConvertedType::NONE),
            Column::Decimal(_) => (Physical::DOUBLE, ConvertedType::NONE),
        };
        let field = Type::primitive_type_builder(name, physical)
            .with_repetition(Repetition::REQUIRED)
            .with_converted_type(converted);
        Ok(Arc::new(field.build()?))
    });
    let fields = fields.collect::<Result<Vec<_>>>()?;
    let schema = Type::group_type_builder("table")
        .with_fields(fields)
        .build()?;
    let mut file =
        SerializedFileWriter::new(File::create(path)?, Arc::new(schema), Arc::default())?;
    let mut rows = file.next_row_group()?;
    for (_, column) in columns {
        let mut writer = rows.next_column()?.expect("one for each field");
        match column {
            Column::Text(values) => {
                let values: Vec<ByteArray> =
                    values.iter().map(|v| ByteArray::from(v.as_str())).collect();
                writer
                    .typed::<ByteArrayType>()
                    .write_batch(&values, None, None)?;
            }
            Column::Whole(values) => {
                writer
                    .typed::<Int64Type>()
                    .write_batch(&values, None, None)?;
            }
            Column::Decimal(values) => {
                writer
                    .typed::<DoubleType>()
                    .write_batch(&values, None, None)?;
            }
        }
        writer.close()?;
    }
    rows.close()?;
    file.close()?;
    Ok(())
}
