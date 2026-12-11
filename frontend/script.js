
const form = document.getElementById("registerform");

if (form) {
    const username_input = document.getElementById("username-input");
    const fullname_input = document.getElementById("fullname-input");
    const email_input = document.getElementById("email-input");
    const password_input = document.getElementById("password-input");

    form.addEventListener("submit", async function(event) {
        event.preventDefault();

        const user = {
            username: username_input.value,
            full_name: fullname_input.value,
            email: email_input.value,
            password: password_input.value
        };

        try {
            const response = await fetch("http://127.0.0.1:3000/register", {
                method: "POST",
                headers: {
                    "Content-Type": "application/json"
                },
                body: JSON.stringify(user)
            });

            const result = await response.text();

            if (response.ok) {
                alert("Registration successful!");
                form.reset();
            } else {
                alert(result);
            }

        } catch (error) {
            alert("Server connection failed!");
            console.log(error);
        }
    });
}


const login_form = document.getElementById("loginform");

if (login_form) {
    const login_email = document.getElementById("login_email-input");
    const login_password = document.getElementById("login_password-input");

    login_form.addEventListener("submit", async function(event) {
        event.preventDefault();

        const user = {
            email: login_email.value,
            password: login_password.value
        };

        try {
            const response = await fetch("http://127.0.0.1:3000/login", {
                method: "POST",
                headers: {
                    "Content-Type": "application/json"
                },
                body: JSON.stringify(user)
            });

            const result = await response.text();

            if (response.ok) {
                alert(result);
                login_form.reset();
            } else {
                alert(result || "Invalid email or password!");
            }

        } catch (error) {
            alert("Server connection failed!");
            console.log(error);
        }
    });
}
