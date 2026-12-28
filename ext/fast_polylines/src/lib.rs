mod polyline;

use magnus::{
    Error, Float, Integer, RArray, RRational, RString, Ruby, TryConvert, Value, function,
    prelude::*, scan_args::scan_args,
};
use polyline::{Encoder, Precision};

fn argument_error(ruby: &Ruby, error: polyline::Error) -> Error {
    Error::new(ruby.exception_arg_error(), error.to_string())
}

fn wrong_type(ruby: &Ruby, value: Value, expected: &str) -> Error {
    // SAFETY: the borrowed class name is copied by `format!` right away.
    let class = unsafe { value.classname() };
    Error::new(
        ruby.exception_type_error(),
        format!("wrong argument type {class} (expected {expected})"),
    )
}

/// Both methods take one required argument, and an optional (or nil) precision.
fn parse_args(ruby: &Ruby, args: &[Value]) -> Result<(Value, Precision), Error> {
    let args = scan_args::<(Value,), (Option<Option<i32>>,), (), (), (), ()>(args)?;
    let precision = match args.optional.0.flatten() {
        Some(value) => Precision::try_from(value).map_err(|e| argument_error(ruby, e))?,
        None => Precision::default(),
    };
    Ok((args.required.0, precision))
}

fn array_from_value(ruby: &Ruby, value: Value) -> Result<RArray, Error> {
    RArray::from_value(value).ok_or_else(|| wrong_type(ruby, value, "Array"))
}

fn coordinate_from_value(ruby: &Ruby, value: Value) -> Result<f64, Error> {
    let is_real = Float::from_value(value).is_some()
        || Integer::from_value(value).is_some()
        || RRational::from_value(value).is_some();
    if !is_real {
        // SAFETY: the borrowed class name is copied by `format!` right away.
        let class = unsafe { value.classname() };
        return Err(Error::new(
            ruby.exception_type_error(),
            format!("no implicit conversion to Float from {class}"),
        ));
    }
    f64::try_convert(value)
}

fn decode(ruby: &Ruby, args: &[Value]) -> Result<RArray, Error> {
    let (value, precision) = parse_args(ruby, args)?;
    let string = RString::from_value(value).ok_or_else(|| wrong_type(ruby, value, "String"))?;

    // SAFETY: `polyline::decode` never calls into Ruby, so the string can be
    // neither modified nor garbage collected while its bytes are borrowed.
    let points = unsafe { polyline::decode(string.as_slice(), precision) }
        .map_err(|e| argument_error(ruby, e))?;

    let array = ruby.ary_new_capa(points.len());
    for point in points {
        let pair = point.map(|value| ruby.float_from_f64(value));
        array.push(ruby.ary_new_from_values(&pair))?;
    }
    Ok(array)
}

fn encode(ruby: &Ruby, args: &[Value]) -> Result<String, Error> {
    let (value, precision) = parse_args(ruby, args)?;
    let points = array_from_value(ruby, value)?;

    let mut encoder = Encoder::new(precision, points.len());
    for point in points {
        let pair = array_from_value(ruby, point)?;
        if pair.len() != 2 {
            return Err(Error::new(
                ruby.exception_arg_error(),
                "wrong number of coordinates",
            ));
        }
        let lat = coordinate_from_value(ruby, pair.entry(0)?)?;
        let lng = coordinate_from_value(ruby, pair.entry(1)?)?;
        encoder
            .push([lat, lng])
            .map_err(|e| argument_error(ruby, e))?;
    }
    Ok(encoder.finish())
}

#[magnus::init]
fn init(ruby: &Ruby) -> Result<(), Error> {
    let module = ruby.define_module("FastPolylines")?;
    module.define_module_function("decode", function!(decode, -1))?;
    module.define_module_function("encode", function!(encode, -1))?;
    Ok(())
}
