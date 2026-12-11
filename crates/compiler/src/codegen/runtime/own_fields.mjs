function __rustier_get_owned_field(object, key, missing) {
  return __rustier_owned_field_reader(object)(object, key, missing);
}

function __rustier_owned_field_reader(object) {
  return __rustier_can_read_own_directly(object)
    ? __rustier_read_direct_owned_field
    : __rustier_read_owned_descriptor;
}

function __rustier_read_direct_owned_field(object, key, missing) {
  return Object.hasOwn(object, key) ? object[key] : missing;
}

function __rustier_read_owned_descriptor(object, key, missing) {
  const descriptor = Object.getOwnPropertyDescriptor(object, key);
  if (descriptor === undefined) return missing;
  if (Object.hasOwn(descriptor, "value")) return descriptor.value;

  const getter = Object.hasOwn(descriptor, "get") ? descriptor.get : undefined;
  return getter === undefined ? undefined : Reflect.apply(getter, object, []);
}
