/*!
 * Copyright (c) 2026 Stanly Silas <vstanlysilas@gmail.com>
 *
 * This file is part of acer-keyboard.
 *
 * acer-keyboard is free software: you can redistribute it and/or modify
 * it under the terms of the GNU General Public License as published by
 * the Free Software Foundation, either version 3 of the License, or
 * (at your option) any later version.
 *
 * This software is distributed in the hope that it will be useful,
 * but WITHOUT ANY WARRANTY; without even the implied warranty of
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
 * GNU General Public License for more details.
 *
 * You should have received a copy of the GNU General Public License
 * along with this software.  If not, see <https://www.gnu.org/licenses/>.
 */
#define pr_fmt(fmt) KBUILD_MODNAME ": " fmt
#include <linux/kernel.h>
#include <linux/module.h>
#include <linux/acpi.h>
#include <linux/platform_device.h>
#include <linux/version.h>
#include <linux/mutex.h>
#include <linux/string.h>
#include <linux/dmi.h>
#include <linux/delay.h>
#include <linux/slab.h>
#include <linux/power_supply.h>
#include "acer_interfaces.h"

#define DRIVER_NAME			"acer_acpi"

#define ACER_DCHU_PATH "\\_SB.DCHU"
#define ACER_DCHU_FAN_MODE_FUNCTION 0x79
#define ACER_DCHU_BUFFER_SIZE 0x100

static DEFINE_MUTEX(acer_dchu_eval_lock);

static const guid_t acer_dchu_guid =
	GUID_INIT(0x93f224e4, 0xfbdc, 0x4bbf,
		  0xad, 0xd6, 0xdb, 0x71, 0xbd, 0xc0, 0xaf, 0xad);

struct acer_acpi_driver_data_t {
	struct acpi_device *adev;
	struct device *dev;
	struct acer_interface_t *acer_interface;
};

static struct acer_acpi_driver_data_t *active_driver_data = NULL;

#define ACER_FLEXICHARGE_BUFFER_SIZE 256

/* Performance status is exposed for the ALG family. The writable sysfs path
 * is restricted separately to AL15G-52/-53 on the BIOS revision whose
 * firmware profile mapping and readback were contributed. FlexiCharger has
 * its own typed setter below. */
static bool acer_alg_status_read_supported(void)
{
	const char *product = dmi_get_system_info(DMI_PRODUCT_NAME);

	if (!dmi_match(DMI_SYS_VENDOR, "Acer") || !product)
		return false;

	return strstr(product, "ALG") != NULL;
}

/* The getter and the typed charging-window setter are enabled only for the
 * ALG family and the Aspire Lite AL15G-52. The setter accepts only an enable
 * flag and the start/stop percentages that the firmware itself reported; it
 * never accepts a raw DSM payload. */
#define ACER_FLEXICHARGER_GET 30
#define ACER_FLEXICHARGER_SET 31
#define ACER_FLEXICHARGER_ENABLED 0
#define ACER_FLEXICHARGER_START 1
#define ACER_FLEXICHARGER_STOP 2
#define ACER_FLEXICHARGER_STARTS_FIRST 16
#define ACER_FLEXICHARGER_STARTS_END 32
#define ACER_FLEXICHARGER_STOPS_FIRST 32
#define ACER_FLEXICHARGER_STOPS_END 48

static bool acer_flexicharger_read_supported(void)
{
	const char *product = dmi_get_system_info(DMI_PRODUCT_NAME);

	if (!dmi_match(DMI_SYS_VENDOR, "Acer") || !product)
		return false;

	/* The Aspire Lite AL15G-52 reports "AL15G-52" rather than "ALG". */
	return strstr(product, "ALG") != NULL ||
	       strstr(product, "AL15G-52") != NULL;
}

static int acer_flexicharger_call(struct acer_acpi_driver_data_t *driver_data,
				  u8 subcommand, const u8 *payload, u8 *output)
{
	union acpi_object argument, package, *result;
	u8 request[ACER_FLEXICHARGE_BUFFER_SIZE] = { 0 };
	guid_t uuid;
	int error = 0;

	if (!driver_data || !driver_data->adev)
		return -ENODEV;
	if (guid_parse(ACER_ACPI_DSM_UUID, &uuid))
		return -EINVAL;
	request[0] = subcommand;
	if (payload)
		memcpy(request + 1, payload, 3);

	argument.type = ACPI_TYPE_BUFFER;
	argument.buffer.length = sizeof(request);
	argument.buffer.pointer = request;
	package.type = ACPI_TYPE_PACKAGE;
	package.package.count = 1;
	package.package.elements = (union acpi_object *)&argument;
	mutex_lock(&acer_dchu_eval_lock);
	result = acpi_evaluate_dsm(acpi_device_handle(driver_data->adev), &uuid,
				  0, 4, &package);
	mutex_unlock(&acer_dchu_eval_lock);
	if (!result)
		return -EIO;

	if (output) {
		if (result->type != ACPI_TYPE_BUFFER ||
		    result->buffer.length != ACER_FLEXICHARGE_BUFFER_SIZE ||
		    !result->buffer.pointer)
			error = -EPROTO;
		else
			memcpy(output, result->buffer.pointer,
			       ACER_FLEXICHARGE_BUFFER_SIZE);
	} else if (result->type == ACPI_TYPE_INTEGER) {
		/* Setters acknowledge with their own function number. */
		if (result->integer.value != 4)
			error = -EPROTO;
	} else if (result->type != ACPI_TYPE_BUFFER ||
		   result->buffer.length != ACER_FLEXICHARGE_BUFFER_SIZE) {
		error = -EPROTO;
	}
	ACPI_FREE(result);
	return error;
}

static bool acer_flexicharger_window_valid(const u8 *data, u8 enabled, u8 start,
					   u8 stop)
{
	unsigned int i;
	bool start_found = false, stop_found = false;

	if (data[ACER_FLEXICHARGER_ENABLED] > 1 ||
	    data[ACER_FLEXICHARGER_START] >= data[ACER_FLEXICHARGER_STOP] ||
	    data[ACER_FLEXICHARGER_STOP] > 100)
		return false;
	if (enabled > 1 || start >= stop || stop > 100)
		return false;
	if (!enabled)
		return start == 95 && stop == 100;
	for (i = ACER_FLEXICHARGER_STARTS_FIRST; i < ACER_FLEXICHARGER_STARTS_END; i++)
		if (data[i] && data[i] == start)
			start_found = true;
	for (i = ACER_FLEXICHARGER_STOPS_FIRST; i < ACER_FLEXICHARGER_STOPS_END; i++)
		if (data[i] && data[i] == stop)
			stop_found = true;
	return start_found && stop_found;
}

static ssize_t flexicharger_status_show(struct device *dev,
					struct device_attribute *attr,
					char *buffer)
{
	struct acer_acpi_driver_data_t *driver_data = READ_ONCE(active_driver_data);
	u8 data[ACER_FLEXICHARGE_BUFFER_SIZE];
	ssize_t length = 0;
	unsigned int i;
	int error;

	if (!acer_flexicharger_read_supported())
		return -EOPNOTSUPP;

	/* DSM function 4, subcommand 30 is the firmware charging-state getter. */
	error = acer_flexicharger_call(driver_data, ACER_FLEXICHARGER_GET, NULL,
				       data);
	if (error)
		return error;
	for (i = 0; i < ACER_FLEXICHARGE_BUFFER_SIZE; i++) {
		length += sysfs_emit_at(buffer, length, "%02x", data[i]);
	}
	length += sysfs_emit_at(buffer, length, "\n");
	return length;
}
static DEVICE_ATTR_RO(flexicharger_status);

static ssize_t flexicharger_limits_show(struct device *dev,
					struct device_attribute *attr,
					char *buffer)
{
	struct acer_acpi_driver_data_t *driver_data = READ_ONCE(active_driver_data);
	u8 data[ACER_FLEXICHARGE_BUFFER_SIZE];
	int error;

	if (!acer_flexicharger_read_supported())
		return -EOPNOTSUPP;
	error = acer_flexicharger_call(driver_data, ACER_FLEXICHARGER_GET, NULL,
				       data);
	if (error)
		return error;
	return sysfs_emit(buffer, "%u %u %u\n", data[ACER_FLEXICHARGER_ENABLED],
			  data[ACER_FLEXICHARGER_START],
			  data[ACER_FLEXICHARGER_STOP]);
}

static ssize_t flexicharger_limits_store(struct device *dev,
					 struct device_attribute *attr,
					 const char *buffer, size_t count)
{
	struct acer_acpi_driver_data_t *driver_data = READ_ONCE(active_driver_data);
	u8 data[ACER_FLEXICHARGE_BUFFER_SIZE], check[ACER_FLEXICHARGE_BUFFER_SIZE];
	u8 payload[3];
	char *copy, *cursor, *token;
	int value[3], fields = 0, error = 0;
	unsigned int attempt;

	if (!acer_flexicharger_read_supported())
		return -EOPNOTSUPP;
	if (!count || count > 64 || memchr(buffer, '\0', count))
		return -EINVAL;

	copy = kstrndup(buffer, count, GFP_KERNEL);
	if (!copy)
		return -ENOMEM;
	cursor = copy;
	while ((token = strsep(&cursor, " \t\n")) != NULL) {
		if (!*token)
			continue;
		if (fields == 3 || kstrtoint(token, 10, &value[fields])) {
			error = -EINVAL;
			break;
		}
		fields++;
	}
	kfree(copy);
	if (error)
		return error;
	if (fields != 3)
		return -EINVAL;

	if (value[0] < 0 || value[0] > 1 || value[1] < 0 || value[1] > 100 ||
	    value[2] < 0 || value[2] > 100)
		return -EINVAL;
	error = acer_flexicharger_call(driver_data, ACER_FLEXICHARGER_GET, NULL,
				       data);
	if (error)
		return error;
	payload[0] = value[0];
	payload[1] = value[1];
	payload[2] = value[2];
	if (!acer_flexicharger_window_valid(data, payload[0], payload[1],
					    payload[2]))
		return -EINVAL;

	error = acer_flexicharger_call(driver_data, ACER_FLEXICHARGER_SET, payload,
				       NULL);
	if (error)
		return error;

	/* Confirm the firmware applied the requested window. */
	for (attempt = 0; attempt < 10; attempt++) {
		error = acer_flexicharger_call(driver_data, ACER_FLEXICHARGER_GET,
					       NULL, check);
		if (error)
			return error;
		if (!memcmp(check, payload, sizeof(payload)))
			return count;
		msleep(50);
	}
	return -EIO;
}
static DEVICE_ATTR(flexicharger_limits, 0644, flexicharger_limits_show,
		   flexicharger_limits_store);

static int acer_flexicharge_add_attributes(struct device *dev)
{
	int error;

	if (!acer_flexicharger_read_supported())
		return 0;
	error = device_create_file(dev, &dev_attr_flexicharger_status);
	if (error)
		return error;
	error = device_create_file(dev, &dev_attr_flexicharger_limits);
	if (error) {
		device_remove_file(dev, &dev_attr_flexicharger_status);
		return error;
	}
	return 0;
}

static void acer_flexicharge_remove_attributes(struct device *dev)
{
	if (!dev || !acer_flexicharger_read_supported())
		return;
	device_remove_file(dev, &dev_attr_flexicharger_limits);
	device_remove_file(dev, &dev_attr_flexicharger_status);
}

/* Keep the contributor's four-profile mapping limited to the matching ALG
 * products and BIOS. The mapping was checked on AL15G-53 and is allow-listed
 * for AL15G-52 on the same BIOS as requested. */
#define ACER_PERF_PROFILE_UNKNOWN 0xff
#define ACER_PERF_PROFILE_MAX 3

static u8 acer_perf_profile_value = ACER_PERF_PROFILE_UNKNOWN;
static DEFINE_MUTEX(acer_perf_profile_lock);
static DEFINE_MUTEX(acer_perf_profile_control_lock);

static bool acer_performance_mode_read_supported(void)
{
	return acer_alg_status_read_supported();
}

/* Only BIOS 1.07.01TACI1 is mapped here. The AL15G-52 and AL15G-53 share this
 * gate, but other ALG models or BIOS revisions must not inherit the mapping.
 */
static bool acer_performance_mode_hw_read_supported(void)
{
	const char *product = dmi_get_system_info(DMI_PRODUCT_NAME);

	return dmi_match(DMI_SYS_VENDOR, "Acer") && product &&
		(strstr(product, "AL15G-52") || strstr(product, "AL15G-53")) &&
		dmi_match(DMI_BIOS_VERSION, "1.07.01TACI1");
}

static int acer_alg_read_profile(u8 *mode)
{
	unsigned long long flags;
	unsigned long long current_mode;
	acpi_status status;

	if (!acer_performance_mode_hw_read_supported())
		return -EOPNOTSUPP;

	status = acpi_evaluate_integer(NULL, "\\PSF4", NULL, &flags);
	if (ACPI_FAILURE(status) || !(flags & BIT(2)))
		return -EOPNOTSUPP;

	status = acpi_evaluate_integer(NULL, "\\_SB.PC00.LPCB.EC.CPCM", NULL,
				       &current_mode);
	if (ACPI_FAILURE(status))
		return -EIO;
	if (current_mode > ACER_PERF_PROFILE_MAX)
		return -ERANGE;

	*mode = (u8)current_mode;
	return 0;
}

void acer_performance_mode_record(u32 mode)
{
	if (!acer_performance_mode_read_supported() || mode > ACER_PERF_PROFILE_MAX)
		return;

	mutex_lock(&acer_perf_profile_lock);
	acer_perf_profile_value = (u8)mode;
	mutex_unlock(&acer_perf_profile_lock);
}
EXPORT_SYMBOL_GPL(acer_performance_mode_record);

static ssize_t performance_mode_show(struct device *dev,
				     struct device_attribute *attr, char *buffer)
{
	u8 mode;
	int ret;

	if (!acer_performance_mode_read_supported())
		return -EOPNOTSUPP;

	if (acer_performance_mode_hw_read_supported()) {
		mutex_lock(&acer_perf_profile_control_lock);
		ret = acer_alg_read_profile(&mode);
		mutex_unlock(&acer_perf_profile_control_lock);
		if (ret)
			return ret;
		return sysfs_emit(buffer, "%u\n", mode);
	}

	mutex_lock(&acer_perf_profile_lock);
	mode = acer_perf_profile_value;
	mutex_unlock(&acer_perf_profile_lock);

	if (mode == ACER_PERF_PROFILE_UNKNOWN)
		return sysfs_emit(buffer, "unknown\n");
	return sysfs_emit(buffer, "%u\n", mode);
}

static int acer_performance_mode_set_locked(u32 mode)
{
	u32 result = 0;
	u8 current_mode;
	int ret;

	if (mode > ACER_PERF_PROFILE_MAX)
		return -EINVAL;
	/* The IOCTL entry point must not bypass the model/BIOS allowlist used by
	 * the sysfs attribute. Generic Acer profile changes use platform_profile.
	 */
	if (!acer_performance_mode_hw_read_supported())
		return -EOPNOTSUPP;

	ret = acer_alg_read_profile(&current_mode);
	if (ret)
		return ret;
	if (current_mode == mode) {
		acer_performance_mode_record(mode);
		return 0;
	}
	/* Performance and Entertainment can raise system power demand. Fail
	 * closed if the kernel cannot confirm external power. */
	if (mode >= 2 && power_supply_is_system_supplied() <= 0)
		return -EAGAIN;

	ret = acer_evaluate_method(ACER_CMD_OPT,
				   (ACER_CMD_OPT_SUB_SET_PERF_PROF << 24) |
					   (mode & 0xff),
				   &result);
	if (ret)
		return ret;

	ret = acer_alg_read_profile(&current_mode);
	if (ret)
		return ret;
	if (current_mode != mode)
		return -EIO;

	acer_performance_mode_record(mode & 0xff);
	return 0;
}

int acer_performance_mode_set(u32 mode)
{
	int ret;

	mutex_lock(&acer_perf_profile_control_lock);
	ret = acer_performance_mode_set_locked(mode);
	mutex_unlock(&acer_perf_profile_control_lock);
	return ret;
}
EXPORT_SYMBOL_GPL(acer_performance_mode_set);

static ssize_t performance_mode_store(struct device *dev,
				      struct device_attribute *attr,
				      const char *buffer, size_t count)
{
	unsigned int mode;
	int ret;

	if (!acer_performance_mode_hw_read_supported())
		return -EOPNOTSUPP;
	ret = kstrtouint(buffer, 10, &mode);
	if (ret || mode > ACER_PERF_PROFILE_MAX)
		return -EINVAL;

	ret = acer_performance_mode_set(mode);
	return ret ? ret : count;
}

static struct device_attribute dev_attr_performance_mode_readonly =
	__ATTR(performance_mode, 0444, performance_mode_show, NULL);
static struct device_attribute dev_attr_performance_mode_readwrite =
	__ATTR(performance_mode, 0644, performance_mode_show,
	       performance_mode_store);

static int acer_performance_mode_add_attribute(struct device *dev)
{
	if (!acer_performance_mode_read_supported())
		return 0;
	if (acer_performance_mode_hw_read_supported())
		return device_create_file(dev, &dev_attr_performance_mode_readwrite);
	return device_create_file(dev, &dev_attr_performance_mode_readonly);
}

static void acer_performance_mode_remove_attribute(struct device *dev)
{
	if (!dev || !acer_performance_mode_read_supported())
		return;
	if (acer_performance_mode_hw_read_supported())
		device_remove_file(dev, &dev_attr_performance_mode_readwrite);
	else
		device_remove_file(dev, &dev_attr_performance_mode_readonly);
}

static int acer_acpi_evaluate(struct acpi_device *device, u8 cmd, u32 arg, union acpi_object **result)
{
	int status;
	acpi_handle handle;
	u64 dsm_rev_dummy = 0x00; // Dummy 0 value since not used
	u64 dsm_func = cmd;
	// Integer package data for argument
	union acpi_object dsm_argv4_package_data[] = {
		{
			.integer.type = ACPI_TYPE_INTEGER,
			.integer.value = arg
		}
	};

	// Package argument
	union acpi_object dsm_argv4 = {
		.package.type = ACPI_TYPE_PACKAGE,
		.package.count = 1,
		.package.elements = dsm_argv4_package_data
	};

	union acpi_object *out_obj;

	guid_t acer_acpi_dsm_uuid;

	status = guid_parse(ACER_ACPI_DSM_UUID, &acer_acpi_dsm_uuid);
	if (status < 0)
		return -ENOENT;

	handle = acpi_device_handle(device);
	if (handle == NULL)
		return -ENODEV;

	out_obj = acpi_evaluate_dsm(handle, &acer_acpi_dsm_uuid, dsm_rev_dummy, dsm_func, &dsm_argv4);
	if (!out_obj) {
		pr_err("failed to evaluate _DSM\n");
		status = -1;
	}
	else {
		if (!IS_ERR_OR_NULL(result)) {
			*result = out_obj;
		}
	}

	return status;
}

static int acer_acpi_interface_method_call(u8 cmd, u32 arg, union acpi_object **result_value)
{
	int status = 0;

	if (!IS_ERR_OR_NULL(active_driver_data)) {
		status = acer_acpi_evaluate(active_driver_data->adev, cmd, arg, result_value);
	} else {
		pr_err("acpi method call exec, no driver data found\n");
		pr_err("..for method_call: %0#4x arg: %0#10x\n", cmd, arg);
		status = -ENODATA;
	}
	// pr_debug("acer_acpi method_call: %0#4x arg: %0#10x result: %0#10x\n", cmd, arg, !IS_ERR_OR_NULL(result_value) ? *result_value : 0);

	return status;
}

struct acer_interface_t acer_acpi_interface = {
	.string_id = ACER_INTERFACE_ACPI_STRID,
	.method_call = acer_acpi_interface_method_call,
};

#if LINUX_VERSION_CODE < KERNEL_VERSION(7, 3, 0)
static int acer_acpi_attach(struct acpi_device *device, struct device *owner)
{
	struct acer_acpi_driver_data_t *driver_data;
	int ret;

	driver_data = devm_kzalloc(owner, sizeof(*driver_data), GFP_KERNEL);
	if (!driver_data)
		return -ENOMEM;

	driver_data->adev = device;
	driver_data->dev = owner;
	driver_data->acer_interface = &acer_acpi_interface;
	ret = acer_flexicharge_add_attributes(owner);
	if (ret)
		return ret;
	ret = acer_performance_mode_add_attribute(owner);
	if (ret) {
		acer_flexicharge_remove_attributes(owner);
		return ret;
	}

	active_driver_data = driver_data;

	pr_debug("acer_acpi driver add\n");

	// Add this interface
	acer_keyboard_add_interface(&acer_acpi_interface);

	pr_info("interface initialized\n");

	return 0;
}
#endif

static void acer_acpi_detach(void)
{
	pr_debug("acer_acpi driver remove\n");
	if (active_driver_data) {
		acer_flexicharge_remove_attributes(active_driver_data->dev);
		acer_performance_mode_remove_attribute(active_driver_data->dev);
	}
	acer_keyboard_remove_interface(&acer_acpi_interface);
	active_driver_data = NULL;
}

#if LINUX_VERSION_CODE < KERNEL_VERSION(7, 3, 0)
static int acer_acpi_add(struct acpi_device *device)
{
	return acer_acpi_attach(device, &device->dev);
}

#if LINUX_VERSION_CODE < KERNEL_VERSION(6, 2, 0)
static int acer_acpi_remove(struct acpi_device *device)
#else
static void acer_acpi_remove(struct acpi_device *device)
#endif
{
	acer_acpi_detach();
#if LINUX_VERSION_CODE < KERNEL_VERSION(6, 2, 0)
	return 0;
#endif
}

static void acer_acpi_notify(struct acpi_device *device, u32 event)
{
	u32 event_value = 0;
	union acpi_object *out_obj;
	int status;
	// struct acer_acpi_driver_data_t *acer_acpi_driver_data;

	status = acer_acpi_evaluate(device, 0x01, 0, &out_obj);
	if (!status) {
			if (out_obj->type == ACPI_TYPE_INTEGER) {
				event_value = (u32)out_obj->integer.value;
				pr_info("firmware hotkey event: source=ACPI notification=0x%04x code=0x%04x\n",
					event, event_value);
			} else {
				pr_err("return type not integer, use acer_evaluate_method2\n");
			}
			ACPI_FREE(out_obj);
	}
	pr_debug("acer_acpi event: %0#6x, acer event value: %0#6x\n", event, event_value);

	// acer_acpi_driver_data = container_of(&device, struct acer_acpi_driver_data_t, adev);
	if (!IS_ERR_OR_NULL(acer_acpi_interface.event_callb)) {
		// Execute registered callback
		acer_acpi_interface.event_callb(event);
	}
}
#else
static void acer_acpi_notify_handler(acpi_handle handle, u32 event, void *context);

static int acer_acpi_probe(struct platform_device *pdev)
{
	struct acpi_device *adev = ACPI_COMPANION(&pdev->dev);
	struct acer_acpi_driver_data_t *driver_data;
	int ret;

	if (!adev)
		return -ENODEV;

	driver_data = devm_kzalloc(&pdev->dev, sizeof(*driver_data), GFP_KERNEL);
	if (!driver_data)
		return -ENOMEM;
	driver_data->adev = adev;
	driver_data->dev = &pdev->dev;
	driver_data->acer_interface = &acer_acpi_interface;
	ret = acer_flexicharge_add_attributes(&pdev->dev);
	if (ret)
		return ret;
	ret = acer_performance_mode_add_attribute(&pdev->dev);
	if (ret) {
		acer_flexicharge_remove_attributes(&pdev->dev);
		return ret;
	}

	ret = devm_acpi_install_notify_handler(&pdev->dev, ACPI_ALL_NOTIFY,
					       acer_acpi_notify_handler, driver_data);
	if (ret)
		return ret;

	active_driver_data = driver_data;
	pr_debug("acer_acpi driver probe\n");
	acer_keyboard_add_interface(&acer_acpi_interface);
	pr_info("interface initialized\n");
	platform_set_drvdata(pdev, driver_data);
	return 0;
}

static void acer_acpi_remove_platform(struct platform_device *pdev)
{
	acer_acpi_detach();
}

static void acer_acpi_notify_handler(acpi_handle handle, u32 event, void *context)
{
	struct acer_acpi_driver_data_t *driver_data = context;
	u32 event_value = 0;
	union acpi_object *out_obj;
	int status;

	status = acer_acpi_evaluate(driver_data->adev, 0x01, 0, &out_obj);
	if (!status) {
		if (out_obj->type == ACPI_TYPE_INTEGER) {
			event_value = (u32)out_obj->integer.value;
			pr_info("firmware hotkey event: source=ACPI notification=0x%04x code=0x%04x\n",
				event, event_value);
		} else {
			pr_err("return type not integer, use acer_evaluate_method2\n");
		}
		ACPI_FREE(out_obj);
	}
	pr_debug("acer_acpi event: %0#6x, acer event value: %0#6x\n", event, event_value);

	if (!IS_ERR_OR_NULL(acer_acpi_interface.event_callb))
		acer_acpi_interface.event_callb(event);
}
#endif

#ifdef CONFIG_PM
static int driver_suspend_callb(struct device *dev)
{
	pr_debug("driver suspend\n");
	return 0;
}

static int driver_resume_callb(struct device *dev)
{
	pr_debug("driver resume\n");
	return 0;
}

static SIMPLE_DEV_PM_OPS(acer_driver_pm_ops, driver_suspend_callb, driver_resume_callb);
#endif

static const struct acpi_device_id acer_acpi_device_ids[] = {
	{ACER_ACPI_RESOURCE_HID, 0},
	{"", 0}
};

#if LINUX_VERSION_CODE < KERNEL_VERSION(7, 3, 0)
static struct acpi_driver acer_acpi_driver = {
	.name = DRIVER_NAME,
	.class = DRIVER_NAME,
#if LINUX_VERSION_CODE < KERNEL_VERSION(6, 10, 0)
	.owner = THIS_MODULE,
#endif
	.ids = acer_acpi_device_ids,
	.flags = ACPI_DRIVER_ALL_NOTIFY_EVENTS,
	.ops = {
		.add = acer_acpi_add,
		.remove = acer_acpi_remove,
		.notify = acer_acpi_notify,
	},
#ifdef CONFIG_PM
	.drv.pm = &acer_driver_pm_ops
#endif
};
#else
static struct platform_driver acer_acpi_driver = {
	.probe = acer_acpi_probe,
	.remove = acer_acpi_remove_platform,
	.driver = {
		.name = DRIVER_NAME,
		.acpi_match_table = acer_acpi_device_ids,
#ifdef CONFIG_PM
		.pm = &acer_driver_pm_ops,
#endif
	},
};
#endif

int acer_dchu_set_fan_mode(u32 mode)
{
	union acpi_object args[4] = {};
	union acpi_object package_element = {};
	struct acpi_object_list input;
	struct acpi_buffer output = { ACPI_ALLOCATE_BUFFER, NULL };
	union acpi_object *obj;
	acpi_handle dchu_handle;
	acpi_status status;
	u8 buffer[ACER_DCHU_BUFFER_SIZE] = { 0 };
	u32 payload;

	if (mode != 0 && mode != 1)
		return -EINVAL;

	/* DCHU fan mode: 0 = Auto, 1 = Max. */
	payload = (0x01u << 24) | mode;
	memcpy(buffer, &payload, sizeof(payload));

	args[0].type = ACPI_TYPE_BUFFER;
	args[0].buffer.pointer = (u8 *)&acer_dchu_guid;
	args[0].buffer.length = sizeof(acer_dchu_guid);

	args[1].type = ACPI_TYPE_INTEGER;
	args[1].integer.value = 1;

	args[2].type = ACPI_TYPE_INTEGER;
	args[2].integer.value = ACER_DCHU_FAN_MODE_FUNCTION;

	package_element.type = ACPI_TYPE_BUFFER;
	package_element.buffer.pointer = buffer;
	package_element.buffer.length = sizeof(buffer);

	args[3].type = ACPI_TYPE_PACKAGE;
	args[3].package.count = 1;
	args[3].package.elements = &package_element;

	input.count = ARRAY_SIZE(args);
	input.pointer = args;

	mutex_lock(&acer_dchu_eval_lock);

	status = acpi_get_handle(NULL, ACER_DCHU_PATH, &dchu_handle);
	if (ACPI_FAILURE(status)) {
		mutex_unlock(&acer_dchu_eval_lock);
		pr_err("DCHU handle unavailable: %s\n",
		       acpi_format_exception(status));
		return -ENODEV;
	}

	status = acpi_evaluate_object(
		dchu_handle, "_DSM", &input, &output);

	mutex_unlock(&acer_dchu_eval_lock);

	if (ACPI_FAILURE(status)) {
		pr_err("DCHU fan mode %u failed: %s\n",
		       mode, acpi_format_exception(status));
		if (output.pointer)
			ACPI_FREE(output.pointer);
		return -EIO;
	}

	if (output.pointer) {
		obj = output.pointer;

		if (obj->type == ACPI_TYPE_INTEGER &&
		    obj->integer.value != ACER_DCHU_FAN_MODE_FUNCTION) {
			pr_err("Unexpected DCHU fan-mode response: 0x%llx\n",
			       obj->integer.value);
			ACPI_FREE(output.pointer);
			return -EIO;
		}

		ACPI_FREE(output.pointer);
	}

	return 0;
}
EXPORT_SYMBOL_GPL(acer_dchu_set_fan_mode);

int acer_dchu_read_status(u8 *buffer, size_t buffer_size)
{
	union acpi_object args[4] = {};
	union acpi_object package_element = {};
	struct acpi_object_list input;
	struct acpi_buffer output = { ACPI_ALLOCATE_BUFFER, NULL };
	union acpi_object *obj;
	acpi_handle dchu_handle;
	acpi_status status;
	u8 payload[ACER_DCHU_BUFFER_SIZE] = { 0 };
	size_t copy_size;

	if (!buffer || buffer_size < 8)
		return -EINVAL;

	args[0].type = ACPI_TYPE_BUFFER;
	args[0].buffer.pointer = (u8 *)&acer_dchu_guid;
	args[0].buffer.length = sizeof(acer_dchu_guid);

	args[1].type = ACPI_TYPE_INTEGER;
	args[1].integer.value = 1;

	args[2].type = ACPI_TYPE_INTEGER;
	args[2].integer.value = 0x0c;

	package_element.type = ACPI_TYPE_BUFFER;
	package_element.buffer.pointer = payload;
	package_element.buffer.length = sizeof(payload);

	args[3].type = ACPI_TYPE_PACKAGE;
	args[3].package.count = 1;
	args[3].package.elements = &package_element;

	input.count = ARRAY_SIZE(args);
	input.pointer = args;

	mutex_lock(&acer_dchu_eval_lock);
	status = acpi_get_handle(NULL, ACER_DCHU_PATH, &dchu_handle);
	if (ACPI_FAILURE(status)) {
		mutex_unlock(&acer_dchu_eval_lock);
		return -ENODEV;
	}

	status = acpi_evaluate_object(dchu_handle, "_DSM", &input, &output);
	mutex_unlock(&acer_dchu_eval_lock);
	if (ACPI_FAILURE(status)) {
		if (output.pointer)
			ACPI_FREE(output.pointer);
		return -EIO;
	}
	if (!output.pointer)
		return -EIO;

	obj = output.pointer;
	if (obj->type != ACPI_TYPE_BUFFER || obj->buffer.length < 8) {
		ACPI_FREE(output.pointer);
		return -EIO;
	}

	memset(buffer, 0, buffer_size);
	copy_size = min_t(size_t, obj->buffer.length, buffer_size);
	memcpy(buffer, obj->buffer.pointer, copy_size);
	ACPI_FREE(output.pointer);
	return 0;
}
EXPORT_SYMBOL_GPL(acer_dchu_read_status);

#if LINUX_VERSION_CODE < KERNEL_VERSION(7, 3, 0)
module_acpi_driver(acer_acpi_driver);
#else
module_platform_driver(acer_acpi_driver);
#endif

MODULE_AUTHOR("Stanly Silas <vstanlysilas@gmail.com>");
MODULE_DESCRIPTION("Driver for Acer ACPI interface");
MODULE_VERSION("0.1.0");
MODULE_LICENSE("GPL");

MODULE_DEVICE_TABLE(acpi, acer_acpi_device_ids);
